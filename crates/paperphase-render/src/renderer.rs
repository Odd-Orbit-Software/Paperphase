use std::collections::{BTreeMap, HashMap};

use anyhow::{Result, anyhow};
use fontdue::{
    Font, FontSettings, Metrics,
    layout::{
        CoordinateSystem, GlyphRasterConfig, HorizontalAlign, Layout as TextLayout, LayoutSettings,
        TextStyle,
    },
};
use paperphase_core::{
    Align, Binding, Component, ContentLayout, FieldKind, FontWeight, IconReference, Layout,
    Overflow, Rect, STATUS_HEIGHT, Snapshot, SnapshotSet, TextBlock, TextSource,
};
use serde::Serialize;

use crate::{Frame, IconPackInfo, IconStore};

const REGULAR_FONT: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");
const BOLD_FONT: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans-Bold.ttf");
const CACHE_BYTES: usize = 2 * 1024 * 1024;
const CACHE_ENTRIES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataState {
    Fresh,
    Stale,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderWarning {
    MissingIcon,
    MissingDataset,
    MissingField,
    MissingRow,
    NullValue,
    IncompatibleFormat,
    GlyphFallback,
    Overflow,
}

#[derive(Debug, Serialize)]
pub struct ComponentReport {
    pub id: String,
    pub state: DataState,
    pub warnings: Vec<RenderWarning>,
    pub blocks: Vec<BlockReport>,
}

#[derive(Debug, Serialize)]
pub struct BlockReport {
    pub id: String,
    /// The visible box in content-local coordinates; None for hidden flow blocks.
    pub rect: Option<Rect>,
    /// Natural unwrapped width and unclipped laid-out height, excluding padding/status.
    pub content_size: Option<ContentSize>,
    /// Actual clipped content, independently of nominal font line spacing.
    pub overflow: bool,
}

#[derive(Debug, Serialize)]
pub struct ContentSize {
    pub minimum_width: u32,
    pub width: u32,
    pub height: u32,
}

struct TextMetrics {
    minimum_width: u32,
    width: u32,
    flow_height: u32,
    visible_height: u32,
    overflow: bool,
    fallback: bool,
}

impl ComponentReport {
    fn warn(&mut self, warning: RenderWarning) {
        if !self.warnings.contains(&warning) {
            self.warnings.push(warning);
        }
    }
    fn missing(&mut self, warning: RenderWarning) -> String {
        self.state = DataState::Unavailable;
        self.warn(warning);
        "—".into()
    }
}

pub struct RenderedFrame {
    pub text: String,
    pub frame: Frame,
    pub components: Vec<ComponentReport>,
}

pub struct Renderer {
    icons: IconStore,
    regular: Font,
    bold: Font,
    flow: TextLayout,
    cache: HashMap<GlyphRasterConfig, (Metrics, Vec<u8>)>,
    cache_bytes: usize,
}

impl Renderer {
    pub fn new() -> Result<Self> {
        Self::with_icons(IconStore::default())
    }

    pub fn icon_catalog(&self) -> Vec<IconPackInfo> {
        self.icons.catalog()
    }

    pub fn with_icons(icons: IconStore) -> Result<Self> {
        let load = |bytes| Font::from_bytes(bytes, FontSettings::default()).map_err(|e| anyhow!(e));
        Ok(Self {
            icons,
            regular: load(REGULAR_FONT)?,
            bold: load(BOLD_FONT)?,
            flow: TextLayout::new(CoordinateSystem::PositiveYDown),
            cache: HashMap::new(),
            cache_bytes: 0,
        })
    }

    pub fn render(
        &mut self,
        layout: &Layout,
        data: &SnapshotSet,
        now: u64,
    ) -> Result<RenderedFrame> {
        self.render_selected(layout, data, now, &BTreeMap::new())
    }

    pub fn render_selected(
        &mut self,
        layout: &Layout,
        data: &SnapshotSet,
        now: u64,
        selected: &BTreeMap<String, String>,
    ) -> Result<RenderedFrame> {
        let resolved = layout.resolve_at(selected, now)?;
        let layout = &resolved;
        data.validate()?;
        let mut frame = Frame::blank(&layout.display)?;
        let index: BTreeMap<_, _> = data
            .snapshots
            .iter()
            .map(|snapshot| {
                (
                    (
                        snapshot.connection_id.as_str(),
                        snapshot.dataset.id.as_str(),
                    ),
                    snapshot,
                )
            })
            .collect();
        let mut reports = Vec::new();
        let mut sections = Vec::new();
        for component in &layout.components {
            let mut report = ComponentReport {
                id: component.id.clone(),
                state: DataState::Fresh,
                warnings: Vec::new(),
                blocks: component
                    .blocks
                    .iter()
                    .map(|block| BlockReport {
                        id: block.id.clone(),
                        rect: None,
                        content_size: None,
                        overflow: false,
                    })
                    .collect(),
            };
            let values: Vec<_> = component
                .blocks
                .iter()
                .map(|block| match &block.source {
                    TextSource::Literal { text } => Ok(text.clone()),
                    TextSource::Field { binding } | TextSource::QrCode { binding, .. } => {
                        Ok(resolve(binding, &index, now, &mut report))
                    }
                    TextSource::Icon { icon, .. } => Ok(match icon {
                        IconReference::Literal { icon_id } => icon_id.clone(),
                        IconReference::Field { binding } => {
                            let value = resolve(binding, &index, now, &mut report);
                            if let Some(snapshot) = index
                                .get(&(binding.connection_id.as_str(), binding.dataset_id.as_str()))
                            {
                                if snapshot.dataset.rows.is_empty() {
                                    String::new()
                                } else if snapshot.dataset.fields.iter().any(|field| {
                                    field.id == binding.field_id && field.kind != FieldKind::Text
                                }) {
                                    report.missing(RenderWarning::IncompatibleFormat)
                                } else {
                                    value
                                }
                            } else {
                                value
                            }
                        }
                    }),
                    TextSource::Clock { clock } => clock.format(now).map_err(Into::into),
                    TextSource::AnalogClock { timezone, .. } => {
                        let (hour, minute) = paperphase_core::local_hour_minute(timezone, now)?;
                        Ok(format!("{hour:02}:{minute:02}"))
                    }
                })
                .collect::<Result<_>>()?;
            self.draw_component(&mut frame, component, &values, &mut report);
            let mut lines = Vec::new();
            for ((block, value), drawn) in component.blocks.iter().zip(values).zip(&report.blocks) {
                if drawn.rect.is_some_and(|r| r.height > 0) && !value.is_empty() {
                    lines.push(match &block.source {
                        // QR values contain encoded modules, and can represent private Wi-Fi details.
                        TextSource::QrCode { .. } => "QR code".to_owned(),
                        _ => value,
                    });
                }
            }
            match report.state {
                DataState::Stale => lines.push("Stale data".into()),
                DataState::Unavailable => lines.push("No data".into()),
                DataState::Fresh => {}
            }
            if !lines.is_empty() {
                sections.push(lines.join("\n"));
            }
            reports.push(report);
        }
        if layout.inverted {
            frame.invert(Rect {
                x: 0,
                y: 0,
                width: frame.width(),
                height: frame.height(),
            });
        }
        Ok(RenderedFrame {
            text: sections.join("\n\n"),
            frame,
            components: reports,
        })
    }

    fn draw_component(
        &mut self,
        frame: &mut Frame,
        component: &Component,
        values: &[String],
        report: &mut ComponentReport,
    ) {
        if component.inverted {
            frame.white(component.rect);
        }
        if component.border {
            frame.outline(component.rect);
        }
        let padding = u32::from(component.padding);
        let inner = Rect {
            x: component.rect.x + padding,
            y: component.rect.y + padding,
            width: component.rect.width - 2 * padding,
            height: component.rect.height - 2 * padding,
        };
        let reserve = if component.has_bindings() {
            STATUS_HEIGHT
        } else {
            0
        };
        let body = Rect {
            height: inner.height - reserve,
            ..inner
        };
        let mut y = body.y;
        for (index, (block, value)) in component.blocks.iter().zip(values).enumerate() {
            if component.content_layout == ContentLayout::Flow && u64::from(y) >= body.bottom() {
                report.warn(RenderWarning::Overflow);
                for hidden in &mut report.blocks[index..] {
                    hidden.overflow = true;
                }
                break;
            }
            let clip = if component.content_layout == ContentLayout::Positioned {
                let rect = block
                    .rect
                    .expect("positioned rectangles validated before rendering");
                Rect {
                    x: body.x + rect.x,
                    y: body.y + rect.y,
                    width: rect.width,
                    height: rect.height,
                }
            } else {
                Rect {
                    y,
                    height: (body.bottom() - u64::from(y)) as u32,
                    ..body
                }
            };
            let metrics = if let TextSource::AnalogClock { numerals, .. } = &block.source {
                self.analog_clock(frame, value, *numerals, block, clip)
            } else if let TextSource::QrCode { size, .. } = &block.source {
                draw_qr(frame, value, u32::from(*size), block.align, clip, report)
            } else if let TextSource::Icon { pack_id, size, .. } = &block.source {
                let size32 = u32::from(*size);
                if !value.is_empty() {
                    if let Some(sprite) = self.icons.get(pack_id, value, *size) {
                        let offset = clip.width.saturating_sub(size32);
                        let left = clip.x
                            + match block.align {
                                Align::Left => 0,
                                Align::Center => offset / 2,
                                Align::Right => offset,
                            };
                        for y in 0..size32.min(clip.height) {
                            for x in 0..size32.min(clip.width) {
                                if sprite.black(
                                    x * u32::from(sprite.size) / size32,
                                    y * u32::from(sprite.size) / size32,
                                ) {
                                    frame.ink(i64::from(left + x), i64::from(clip.y + y), clip);
                                }
                            }
                        }
                    } else {
                        report.warn(RenderWarning::MissingIcon);
                        self.text(frame, "?", block, clip);
                    }
                }
                TextMetrics {
                    minimum_width: size32,
                    width: size32,
                    flow_height: size32,
                    visible_height: size32.min(clip.height),
                    overflow: size32 > clip.width || size32 > clip.height,
                    fallback: false,
                }
            } else {
                self.text(frame, value, block, clip)
            };
            report.blocks[index].content_size = Some(ContentSize {
                minimum_width: metrics.minimum_width,
                width: metrics.width,
                height: metrics.flow_height.max(metrics.visible_height),
            });
            report.blocks[index].rect =
                Some(if component.content_layout == ContentLayout::Positioned {
                    block.rect.expect("validated")
                } else {
                    Rect {
                        x: 0,
                        y: y - body.y,
                        width: body.width,
                        height: metrics.visible_height.min(clip.height),
                    }
                });
            report.blocks[index].overflow = metrics.overflow;
            if metrics.overflow {
                report.warn(RenderWarning::Overflow);
            }
            if metrics.fallback {
                report.warn(RenderWarning::GlyphFallback);
            }
            y = y
                .saturating_add(metrics.flow_height)
                .saturating_add(u32::from(component.gap));
        }
        let label = match report.state {
            DataState::Fresh => None,
            DataState::Stale => Some("STALE DATA"),
            DataState::Unavailable => Some("NO DATA"),
        };
        if let Some(label) = label {
            let clip = Rect {
                y: body.bottom() as u32 + 2,
                height: STATUS_HEIGHT - 2,
                ..inner
            };
            let style = TextBlock {
                id: "host-data-status".into(),
                source: TextSource::Literal {
                    text: String::new(),
                },
                font_size: 11,
                font_weight: FontWeight::Bold,
                align: Align::Left,
                overflow: Overflow::Clip,
                rect: None,
            };
            self.text(frame, label, &style, clip);
        }
        if component.inverted {
            frame.invert(component.rect);
        }
    }

    /// A round face with hour marks and hands. `value` is the local "HH:MM".
    fn analog_clock(
        &mut self,
        frame: &mut Frame,
        value: &str,
        numerals: bool,
        style: &TextBlock,
        clip: Rect,
    ) -> TextMetrics {
        let diameter = clip.width.min(clip.height);
        let metrics = TextMetrics {
            minimum_width: diameter,
            width: diameter,
            flow_height: diameter,
            visible_height: diameter,
            overflow: false,
            fallback: false,
        };
        let Some((hour, minute)) = value
            .split_once(':')
            .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)))
        else {
            return metrics;
        };
        if diameter < 16 {
            return metrics;
        }
        let offset = clip.width - diameter;
        let left = clip.x
            + match style.align {
                Align::Left => 0,
                Align::Center => offset / 2,
                Align::Right => offset,
            };
        let face = Rect {
            x: left,
            y: clip.y,
            width: diameter,
            height: diameter,
        };
        let radius = diameter as f32 / 2.0;
        let (cx, cy) = (face.x as f32 + radius, face.y as f32 + radius);
        let rim = (diameter as f32 / 40.0).max(2.0);
        // Rim.
        for y in face.y..face.y + diameter {
            for x in face.x..face.x + diameter {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                if d <= radius && d >= radius - rim {
                    frame.ink(i64::from(x), i64::from(y), face);
                }
            }
        }
        let point = |fraction: f32, length: f32| {
            let angle = fraction * std::f32::consts::TAU;
            (cx + length * angle.sin(), cy - length * angle.cos())
        };
        // Hour marks: longer and thicker at 12, 3, 6 and 9.
        for mark in 0..12 {
            let quarter = mark % 3 == 0;
            if numerals && quarter {
                continue;
            }
            let inner = radius - rim - radius * if quarter { 0.16 } else { 0.09 };
            let width = if quarter { rim * 1.6 } else { rim };
            let fraction = mark as f32 / 12.0;
            line(
                frame,
                point(fraction, inner),
                point(fraction, radius - rim),
                width,
                face,
            );
        }
        if numerals {
            for (label, fraction) in [("12", 0.0), ("3", 0.25), ("6", 0.5), ("9", 0.75)] {
                let (x, y) = point(fraction, radius * 0.74);
                let size = u32::from(style.font_size);
                let width = size * 2;
                let rect = Rect {
                    x: (x - width as f32 / 2.0).max(face.x as f32) as u32,
                    y: (y - size as f32 * 0.6).max(face.y as f32) as u32,
                    width: width.min(diameter),
                    height: (size + size / 3).min(diameter),
                };
                let numeral = TextBlock {
                    id: "clock-numeral".into(),
                    source: TextSource::Literal {
                        text: String::new(),
                    },
                    font_size: style.font_size,
                    font_weight: style.font_weight,
                    align: Align::Center,
                    overflow: Overflow::Clip,
                    rect: None,
                };
                self.text(frame, label, &numeral, rect);
            }
        }
        // Hands. The hour hand advances with the minutes.
        let hour_fraction = ((hour % 12) as f32 + minute as f32 / 60.0) / 12.0;
        let minute_fraction = minute as f32 / 60.0;
        // With numerals, keep the hands inside the numeral ring.
        let (hour_length, minute_length) = if numerals { (0.42, 0.6) } else { (0.5, 0.78) };
        line(
            frame,
            (cx, cy),
            point(hour_fraction, radius * hour_length),
            rim * 2.2,
            face,
        );
        line(
            frame,
            (cx, cy),
            point(minute_fraction, radius * minute_length),
            rim * 1.4,
            face,
        );
        line(frame, (cx, cy), (cx, cy), rim * 3.0, face);
        metrics
    }

    /// Preserve flow advance while also reporting a box covering visible glyphs.
    fn text(
        &mut self,
        frame: &mut Frame,
        text: &str,
        style: &TextBlock,
        clip: Rect,
    ) -> TextMetrics {
        let font = match style.font_weight {
            FontWeight::Regular => &self.regular,
            FontWeight::Bold => &self.bold,
        };
        let mut fallback = false;
        let mut text: String = text
            .chars()
            .filter_map(|ch| {
                if ch == '\r' {
                    return None;
                }
                let ch = if ch == '\t' { ' ' } else { ch };
                if ch != '\n' && font.lookup_glyph_index(ch) == 0 {
                    fallback = true;
                    Some('\u{fffd}')
                } else {
                    Some(ch)
                }
            })
            .collect();
        let px = f32::from(style.font_size);
        let minimum_width = text
            .chars()
            .map(|ch| font.metrics(ch, px).advance_width.ceil() as u32)
            .max()
            .unwrap_or(0);
        let natural_width = if matches!(style.overflow, Overflow::Wrap) {
            text.lines()
                .map(|line| measure(font, line, px).ceil() as u32)
                .max()
                .unwrap_or(0)
        } else {
            measure(font, &text.replace('\n', " "), px).ceil() as u32
        };
        let width = clip.width as f32;
        let wrap = matches!(style.overflow, Overflow::Wrap);
        let mut overflow = false;
        if !wrap {
            text = text.replace('\n', " ");
            if measure(font, &text, px) > width {
                overflow = true;
                if matches!(style.overflow, Overflow::Ellipsis) {
                    let end = measure(font, "…", px);
                    let mut shortened = String::new();
                    let mut advance = 0.0;
                    if end <= width {
                        for ch in text.chars() {
                            let next = font.metrics(ch, px).advance_width.ceil();
                            if advance + next + end > width {
                                break;
                            }
                            advance += next;
                            shortened.push(ch);
                        }
                        shortened.push('…');
                    }
                    text = shortened;
                }
            }
        }
        let align = match style.align {
            Align::Left => HorizontalAlign::Left,
            Align::Center => HorizontalAlign::Center,
            Align::Right => HorizontalAlign::Right,
        };
        let offset = if wrap {
            0.0
        } else {
            let space = (width - measure(font, &text, px)).max(0.0);
            match style.align {
                Align::Left => 0.0,
                Align::Center => space / 2.0,
                Align::Right => space,
            }
        };
        self.flow.reset(&LayoutSettings {
            x: clip.x as f32 + offset,
            y: clip.y as f32,
            max_width: wrap.then_some(width),
            horizontal_align: align,
            line_height: 1.15,
            ..LayoutSettings::default()
        });
        self.flow.append(&[font], &TextStyle::new(&text, px, 0));
        let height = self.flow.height().ceil() as u32;
        let mut visible_height = height;
        // Line advance includes leading/descender room. A tight positioned box
        // is only vertically clipped when visible ink actually leaves it.
        for glyph in self.flow.glyphs() {
            if glyph.width == 0 || glyph.height == 0 {
                continue;
            }
            let x = glyph.x.round() as i64;
            let y = glyph.y.round() as i64;
            visible_height =
                visible_height.max((y + glyph.height as i64 - i64::from(clip.y)).max(0) as u32);
            if x >= clip.right() as i64
                || y >= clip.bottom() as i64
                || x + glyph.width as i64 <= i64::from(clip.x)
                || y + glyph.height as i64 <= i64::from(clip.y)
            {
                overflow = true;
                continue;
            }
            if !self.cache.contains_key(&glyph.key) {
                let (metrics, bitmap) = font.rasterize_config(glyph.key);
                if self.cache.len() >= CACHE_ENTRIES
                    || self.cache_bytes + bitmap.len() > CACHE_BYTES
                {
                    self.cache.clear();
                    self.cache_bytes = 0;
                }
                self.cache_bytes += bitmap.len();
                self.cache.insert(glyph.key, (metrics, bitmap));
            }
            let (metrics, bitmap) = &self.cache[&glyph.key];
            for row in 0..metrics.height {
                for column in 0..metrics.width {
                    if bitmap[row * metrics.width + column] >= 128 {
                        let ink_x = x + column as i64;
                        let ink_y = y + row as i64;
                        overflow |= ink_x < i64::from(clip.x)
                            || ink_x >= clip.right() as i64
                            || ink_y < i64::from(clip.y)
                            || ink_y >= clip.bottom() as i64;
                        frame.ink(ink_x, ink_y, clip);
                    }
                }
            }
        }
        TextMetrics {
            minimum_width,
            width: natural_width,
            flow_height: height,
            visible_height,
            overflow,
            fallback,
        }
    }
}

fn draw_qr(
    frame: &mut Frame,
    value: &str,
    size: u32,
    align: Align,
    clip: Rect,
    report: &mut ComponentReport,
) -> TextMetrics {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let matrix = value.split_once(':').and_then(|(width, encoded)| {
        let width: u32 = width.parse().ok()?;
        if !(21..=177).contains(&width) || !(width - 21).is_multiple_of(4) {
            return None;
        }
        let bits = STANDARD.decode(encoded).ok()?;
        (bits.len() == (width * width).div_ceil(8) as usize).then_some((width, bits))
    });
    let minimum = matrix.as_ref().map_or(29, |(width, _)| width + 8);
    let extent = size.min(clip.width).min(clip.height);
    let clipped = extent < size || extent < minimum;
    if let Some((width, bits)) = matrix {
        if !clipped {
            let scale = extent / minimum;
            let left = clip.x
                + match align {
                    Align::Left => 0,
                    Align::Center => (clip.width - size) / 2,
                    Align::Right => clip.width - size,
                };
            let margin = (size - width * scale) / 2;
            frame.white(Rect {
                x: left,
                y: clip.y,
                width: size,
                height: size,
            });
            for y in 0..width {
                for x in 0..width {
                    let i = (y * width + x) as usize;
                    if bits[i / 8] & (0x80 >> (i % 8)) != 0 {
                        for dy in 0..scale {
                            for dx in 0..scale {
                                frame.ink(
                                    i64::from(left + margin + x * scale + dx),
                                    i64::from(clip.y + margin + y * scale + dy),
                                    clip,
                                );
                            }
                        }
                    }
                }
            }
        }
    } else if report.state != DataState::Unavailable {
        report.warn(RenderWarning::IncompatibleFormat);
    }
    TextMetrics {
        minimum_width: minimum,
        width: size.max(minimum),
        flow_height: size.max(minimum),
        visible_height: size.min(clip.height),
        overflow: clipped,
        fallback: false,
    }
}

fn measure(font: &Font, text: &str, px: f32) -> f32 {
    text.chars()
        .map(|ch| font.metrics(ch, px).advance_width.ceil())
        .sum()
}

fn resolve(
    binding: &Binding,
    index: &BTreeMap<(&str, &str), &Snapshot>,
    now: u64,
    report: &mut ComponentReport,
) -> String {
    let Some(snapshot) = index.get(&(binding.connection_id.as_str(), binding.dataset_id.as_str()))
    else {
        return report.missing(RenderWarning::MissingDataset);
    };
    if snapshot.is_stale(now) {
        report.state = report.state.max(DataState::Stale);
    }
    let Some(field) = snapshot
        .dataset
        .fields
        .iter()
        .find(|field| field.id == binding.field_id)
    else {
        return report.missing(RenderWarning::MissingField);
    };
    if snapshot.dataset.rows.is_empty() {
        return "No items".into();
    }
    let Some(row) = snapshot.dataset.rows.get(binding.row) else {
        return report.missing(RenderWarning::MissingRow);
    };
    let value = &row[&binding.field_id];
    if value.is_null() {
        return report.missing(RenderWarning::NullValue);
    }
    if binding.decimals.is_some() && field.kind != FieldKind::Number {
        return report.missing(RenderWarning::IncompatibleFormat);
    }
    let value = if let Some(decimals) = binding.decimals {
        format!(
            "{:.*}",
            decimals as usize,
            value.as_f64().expect("validated number")
        )
    } else if let Some(text) = value.as_str() {
        text.to_owned()
    } else {
        value.to_string()
    };
    format!("{}{value}{}", binding.prefix, binding.suffix)
}

/// Ink every pixel whose centre lies within `width / 2` of the segment.
fn line(frame: &mut Frame, from: (f32, f32), to: (f32, f32), width: f32, clip: Rect) {
    let half = width / 2.0;
    let (min_x, max_x) = (from.0.min(to.0) - half, from.0.max(to.0) + half);
    let (min_y, max_y) = (from.1.min(to.1) - half, from.1.max(to.1) + half);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx * dx + dy * dy;
    for y in min_y.floor().max(0.0) as i64..=max_y.ceil() as i64 {
        for x in min_x.floor().max(0.0) as i64..=max_x.ceil() as i64 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let t = if length == 0.0 {
                0.0
            } else {
                (((px - from.0) * dx + (py - from.1) * dy) / length).clamp(0.0, 1.0)
            };
            let (nx, ny) = (from.0 + t * dx - px, from.1 + t * dy - py);
            if nx * nx + ny * ny <= half * half {
                frame.ink(x, y, clip);
            }
        }
    }
}
