use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{ClockSpec, Dataset, RefreshHint, Result, require, valid_id};

pub const MAX_PIXELS: u64 = 4_194_304;
pub const STATUS_HEIGHT: u32 = 18;
pub const MIN_ELEMENT_SIZE: u32 = 8;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DisplaySpec {
    /// A simulator profile, not an automatically detected hardware model.
    pub id: String,
    pub width: u32,
    pub height: u32,
}

impl DisplaySpec {
    pub fn validate(&self) -> Result<()> {
        require(valid_id(&self.id), "display.id", "invalid identifier")?;
        require(
            self.width > 0 && self.height > 0 && self.width <= 4096 && self.height <= 4096,
            "display",
            "dimensions must be 1–4096 pixels",
        )?;
        require(
            u64::from(self.width) * u64::from(self.height) <= MAX_PIXELS,
            "display",
            "pixel budget exceeded",
        )
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn right(self) -> u64 {
        u64::from(self.x) + u64::from(self.width)
    }
    pub fn bottom(self) -> u64 {
        u64::from(self.y) + u64::from(self.height)
    }
    pub fn intersects(self, other: Self) -> bool {
        self.width > 0
            && self.height > 0
            && other.width > 0
            && other.height > 0
            && u64::from(self.x) < other.right()
            && u64::from(other.x) < self.right()
            && u64::from(self.y) < other.bottom()
            && u64::from(other.y) < self.bottom()
    }
    pub fn contains(self, x: i64, y: i64) -> bool {
        x >= i64::from(self.x)
            && y >= i64::from(self.y)
            && x < self.right() as i64
            && y < self.bottom() as i64
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub schema_version: u32,
    pub display: DisplaySpec,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<crate::DisplayPage>,
    pub components: Vec<Component>,
    /// Flip the whole frame after drawing. Inverted components flip again,
    /// so they stay in contrast with the rest of the display.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inverted: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub rect: Rect,
    #[serde(default = "default_padding")]
    pub padding: u16,
    #[serde(default = "default_gap")]
    pub gap: u16,
    #[serde(default)]
    pub border: bool,
    /// Draw white on black by flipping every pixel in the component rectangle.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inverted: bool,
    #[serde(default)]
    pub content_layout: ContentLayout,
    #[serde(default)]
    pub refresh_hint: RefreshHint,
    /// Minimum seconds between partial updates of this component's pixels.
    /// Absent means the display profile's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_update_secs: Option<u32>,
    pub blocks: Vec<TextBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Rotation>,
}

/// One stable display rectangle containing independent, non-nested components.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rotation {
    pub interval_secs: u32,
    #[serde(default)]
    pub paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_member: Option<String>,
    pub members: Vec<Component>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContentLayout {
    #[default]
    Flow,
    Positioned,
}

fn default_font_size() -> u16 {
    20
}

fn default_padding() -> u16 {
    12
}
fn default_gap() -> u16 {
    8
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TextBlock {
    pub id: String,
    pub source: TextSource,
    #[serde(default = "default_font_size")]
    pub font_size: u16,
    #[serde(default, skip_serializing_if = "FontWeight::is_bold")]
    pub font_weight: FontWeight,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub overflow: Overflow,
    /// Content-local coordinates, excluding padding and the host status strip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<Rect>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FontWeight {
    Regular,
    #[default]
    Bold,
}

impl FontWeight {
    fn is_bold(&self) -> bool {
        *self == Self::Bold
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Overflow {
    #[default]
    Wrap,
    Clip,
    Ellipsis,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TextSource {
    Literal {
        text: String,
    },
    Field {
        binding: Binding,
    },
    QrCode {
        binding: Binding,
        size: u16,
    },
    Clock {
        clock: ClockSpec,
    },
    /// A round clock face with hour and minute hands, drawn by the renderer.
    AnalogClock {
        timezone: String,
        #[serde(default)]
        numerals: bool,
    },
    Icon {
        pack_id: String,
        icon: IconReference,
        size: u16,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum IconReference {
    Literal { icon_id: String },
    Field { binding: Binding },
}
impl TextSource {
    pub fn binding(&self) -> Option<&Binding> {
        match self {
            Self::Field { binding }
            | Self::QrCode { binding, .. }
            | Self::Icon {
                icon: IconReference::Field { binding },
                ..
            } => Some(binding),
            _ => None,
        }
    }
}
impl Binding {
    fn validate(&self, path: &str) -> Result<()> {
        for (name, id) in [
            ("connection_id", &self.connection_id),
            ("dataset_id", &self.dataset_id),
            ("field_id", &self.field_id),
        ] {
            require(
                valid_id(id),
                format!("{path}.source.binding.{name}"),
                "invalid identifier",
            )?;
        }
        require(
            self.row < 512,
            format!("{path}.source.binding.row"),
            "row index must be below 512",
        )?;
        require(
            self.decimals.is_none_or(|n| n <= 6),
            path,
            "decimal precision must be at most six",
        )?;
        require(
            self.prefix.len() <= 128 && self.suffix.len() <= 128,
            path,
            "format prefix/suffix byte limit exceeded",
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub connection_id: String,
    pub dataset_id: String,
    pub field_id: String,
    #[serde(default)]
    pub row: usize,
    #[serde(default)]
    pub decimals: Option<u8>,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
}

/// The shortest per-component update interval the editor and host accept.
pub const MIN_UPDATE_SECS: u32 = 10;

impl Component {
    pub fn content_bounds(&self) -> Rect {
        let padding = 2 * u32::from(self.padding);
        Rect {
            x: 0,
            y: 0,
            width: self.rect.width.saturating_sub(padding),
            height: self.rect.height.saturating_sub(
                padding
                    + if self.has_bindings() {
                        STATUS_HEIGHT
                    } else {
                        0
                    },
            ),
        }
    }
    pub fn has_bindings(&self) -> bool {
        self.blocks
            .iter()
            .any(|block| block.source.binding().is_some())
    }
}

impl Layout {
    pub fn validate(&self) -> Result<()> {
        require(
            self.schema_version == 1,
            "layout.schema_version",
            "unsupported schema version",
        )?;
        self.display.validate()?;
        require(
            self.components.len() <= 64,
            "layout.components",
            "component limit exceeded",
        )?;
        crate::pages::validate(&self.pages, &self.components)?;
        let mut ids = BTreeSet::new();
        let mut text_bytes = 0;
        let mut presentations = 0;
        for (i, component) in self.components.iter().enumerate() {
            let path = format!("layout.components[{i}]");
            require(
                valid_id(&component.id),
                format!("{path}.id"),
                "invalid identifier",
            )?;
            require(
                ids.insert(&component.id),
                format!("{path}.id"),
                "duplicate identifier",
            )?;
            require(
                component
                    .label
                    .as_ref()
                    .is_none_or(|label| !label.trim().is_empty() && label.len() <= 256),
                format!("{path}.label"),
                "component name must be 1–256 bytes",
            )?;
            let rect = component.rect;
            require(
                rect.width >= 32 && rect.height >= 32,
                format!("{path}.rect"),
                "minimum component size is 32 × 32",
            )?;
            require(
                component
                    .min_update_secs
                    .is_none_or(|secs| (MIN_UPDATE_SECS..=86_400).contains(&secs)),
                format!("{path}.min_update_secs"),
                "update interval must be 10–86400 seconds",
            )?;
            require(
                rect.right() <= u64::from(self.display.width)
                    && rect.bottom() <= u64::from(self.display.height),
                format!("{path}.rect"),
                "component extends outside the display",
            )?;
            require(
                component.padding <= 64 && component.gap <= 64,
                &path,
                "padding and gap must be at most 64 pixels",
            )?;
            for other in &self.components[..i] {
                require(
                    !rect.intersects(other.rect)
                        || matches!((self.page_for(&component.id), self.page_for(&other.id)), (Some(a), Some(b)) if a != b),
                    format!("{path}.rect"),
                    "component overlaps another component",
                )?;
            }
            if let Some(rotation) = &component.rotation {
                require(
                    component.blocks.is_empty()
                        && component.padding == 0
                        && component.gap == 0
                        && !component.border
                        && !component.inverted
                        && component.min_update_secs.is_none()
                        && component.content_layout == ContentLayout::Flow,
                    &path,
                    "a rotating area uses its members' content and appearance",
                )?;
                require(
                    (5..=86400).contains(&rotation.interval_secs),
                    format!("{path}.rotation.interval_secs"),
                    "item duration must be 5–86400 seconds",
                )?;
                require(
                    (1..=8).contains(&rotation.members.len()),
                    format!("{path}.rotation.members"),
                    "a rotating area must contain 1–8 items",
                )?;
                let mut member_ids = BTreeSet::new();
                for (index, member) in rotation.members.iter().enumerate() {
                    let member_path = format!("{path}.rotation.members[{index}]");
                    require(
                        member.rotation.is_none(),
                        &member_path,
                        "rotating areas cannot be nested",
                    )?;
                    require(
                        member_ids.insert(&member.id),
                        &member_path,
                        "duplicate item identifier",
                    )?;
                    require(
                        member.rect.x == 0 && member.rect.y == 0,
                        &member_path,
                        "item coordinates must be relative to the area",
                    )?;
                    let scene = Layout {
                        schema_version: 1,
                        display: DisplaySpec {
                            id: "rotation-item".into(),
                            width: rect.width,
                            height: rect.height,
                        },
                        pages: vec![],
                        components: vec![member.clone()],
                        inverted: false,
                    };
                    scene.validate().map_err(|error| crate::ValidationError {
                        path: member_path.clone(),
                        message: error.to_string(),
                    })?;
                    for block in &member.blocks {
                        text_bytes += match &block.source {
                            TextSource::Literal { text } => text.len(),
                            TextSource::Field { binding } => {
                                binding.prefix.len() + binding.suffix.len()
                            }
                            _ => 0,
                        };
                    }
                }
                require(
                    rotation
                        .paused_member
                        .as_ref()
                        .is_none_or(|id| member_ids.contains(id)),
                    format!("{path}.rotation.paused_member"),
                    "paused item does not exist",
                )?;
                presentations += rotation.members.len();
                continue;
            }
            presentations += 1;
            let padding = 2 * u32::from(component.padding);
            let status = if component.has_bindings() {
                STATUS_HEIGHT
            } else {
                0
            };
            require(
                rect.width > padding && rect.height > padding + status,
                format!("{path}.rect"),
                "insufficient space for padding and data status",
            )?;
            require(
                !component.blocks.is_empty() && component.blocks.len() <= 32,
                format!("{path}.blocks"),
                "must have 1–32 text blocks",
            )?;
            let mut block_ids = BTreeSet::new();
            for (j, block) in component.blocks.iter().enumerate() {
                let path = format!("{path}.blocks[{j}]");
                match (component.content_layout, block.rect) {
                    (ContentLayout::Flow, None) => {}
                    (ContentLayout::Flow, Some(_)) => require(
                        false,
                        format!("{path}.rect"),
                        "flow elements must not have positioned rectangles",
                    )?,
                    (ContentLayout::Positioned, None) => require(
                        false,
                        format!("{path}.rect"),
                        "positioned elements require a rectangle",
                    )?,
                    (ContentLayout::Positioned, Some(rect)) => {
                        let bounds = component.content_bounds();
                        require(
                            rect.width >= MIN_ELEMENT_SIZE && rect.height >= MIN_ELEMENT_SIZE,
                            format!("{path}.rect"),
                            "minimum element size is 8 × 8",
                        )?;
                        require(
                            rect.right() <= u64::from(bounds.width)
                                && rect.bottom() <= u64::from(bounds.height),
                            format!("{path}.rect"),
                            "element extends outside the content area",
                        )?;
                    }
                }
                require(
                    valid_id(&block.id) && block_ids.insert(&block.id),
                    format!("{path}.id"),
                    "invalid or duplicate identifier",
                )?;
                require(
                    (8..=256).contains(&block.font_size),
                    format!("{path}.font_size"),
                    "font size must be 8–256 pixels",
                )?;
                match &block.source {
                    TextSource::Clock { clock } => clock.validate().map_err(|mut error| {
                        error.path = format!("{path}.source.clock.{}", error.path);
                        error
                    })?,
                    TextSource::AnalogClock { timezone, .. } => {
                        crate::clock::validate_timezone(timezone).map_err(|mut error| {
                            error.path = format!("{path}.source.{}", error.path);
                            error
                        })?
                    }
                    TextSource::Literal { text } => {
                        require(
                            text.len() <= 4096,
                            format!("{path}.source.text"),
                            "text byte limit exceeded",
                        )?;
                        text_bytes += text.len();
                    }
                    TextSource::Field { binding } => {
                        binding.validate(&path)?;
                        text_bytes += binding.prefix.len() + binding.suffix.len();
                    }
                    TextSource::QrCode { binding, size } => {
                        binding.validate(&path)?;
                        require(
                            (29..=512).contains(size),
                            &path,
                            "QR size must be 29–512 pixels",
                        )?;
                        require(
                            binding.prefix.is_empty()
                                && binding.suffix.is_empty()
                                && binding.decimals.is_none(),
                            &path,
                            "QR bindings require an unformatted module matrix",
                        )?;
                    }
                    TextSource::Icon {
                        pack_id,
                        icon,
                        size,
                    } => {
                        require(
                            valid_id(pack_id),
                            format!("{path}.source.pack_id"),
                            "invalid icon pack identifier",
                        )?;
                        require(
                            (8..=256).contains(size),
                            format!("{path}.source.size"),
                            "icon size must be 8–256 pixels",
                        )?;
                        match icon {
                            IconReference::Literal { icon_id } => require(
                                valid_id(icon_id),
                                format!("{path}.source.icon"),
                                "invalid icon identifier",
                            )?,
                            IconReference::Field { binding } => {
                                binding.validate(&path)?;
                                require(
                                    binding.decimals.is_none()
                                        && binding.prefix.is_empty()
                                        && binding.suffix.is_empty(),
                                    format!("{path}.source.icon"),
                                    "icon bindings cannot apply text formatting",
                                )?;
                            }
                        }
                    }
                }
            }
        }
        require(
            presentations <= 128,
            "layout.components",
            "total presentation limit exceeded",
        )?;
        require(
            text_bytes <= 65536,
            "layout",
            "total text byte limit exceeded",
        )
    }

    pub fn page_for(&self, component: &str) -> Option<&str> {
        self.pages
            .iter()
            .find(|p| p.components.iter().any(|c| c == component))
            .map(|p| p.id.as_str())
    }

    pub fn resolve_at(&self, selected: &BTreeMap<String, String>, at: u64) -> Result<Self> {
        if self.pages.is_empty() || selected.contains_key(crate::PAGE_SELECTION) {
            return self.resolve_rotations(selected);
        }
        let mut choice = selected.clone();
        let first = self
            .pages
            .iter()
            .find(|p| p.eligible(at))
            .map_or("", |p| p.id.as_str());
        choice.insert(crate::PAGE_SELECTION.into(), first.into());
        self.resolve_rotations(&choice)
    }

    /// Resolve exactly one presentation per area; previews default to its first item.
    pub fn resolve_rotations(&self, selected: &BTreeMap<String, String>) -> Result<Self> {
        self.validate()?;
        for (area, item) in selected {
            if area == crate::PAGE_SELECTION {
                require(
                    !self.pages.is_empty()
                        && (item.is_empty() || self.pages.iter().any(|p| &p.id == item)),
                    "pages",
                    "unknown display page",
                )?;
                continue;
            }
            require(
                self.components
                    .iter()
                    .find(|c| &c.id == area)
                    .and_then(|c| c.rotation.as_ref())
                    .is_some_and(|rotation| {
                        rotation.members.iter().any(|member| &member.id == item)
                    }),
                "rotation_selection",
                "unknown rotating area or item",
            )?;
        }
        let mut resolved = self.clone();
        if !self.pages.is_empty() {
            let page = selected
                .get(crate::PAGE_SELECTION)
                .map(String::as_str)
                .unwrap_or(&self.pages[0].id);
            resolved
                .components
                .retain(|c| self.page_for(&c.id).is_none_or(|id| id == page));
            resolved.pages.clear();
        }
        for component in &mut resolved.components {
            let Some(rotation) = &component.rotation else {
                continue;
            };
            let id = selected
                .get(&component.id)
                .or(rotation.paused_member.as_ref());
            let mut member = rotation
                .members
                .iter()
                .find(|member| Some(&member.id) == id)
                .unwrap_or(&rotation.members[0])
                .clone();
            member.id = component.id.clone();
            member.rect.x = component.rect.x;
            member.rect.y = component.rect.y;
            member.refresh_hint = if component.refresh_hint == RefreshHint::Full
                || member.refresh_hint == RefreshHint::Full
            {
                RefreshHint::Full
            } else if component.refresh_hint == RefreshHint::Partial
                || member.refresh_hint == RefreshHint::Partial
            {
                RefreshHint::Partial
            } else {
                RefreshHint::Automatic
            };
            *component = member;
        }
        Ok(resolved)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub connection_id: String,
    pub dataset: Dataset,
    pub last_success_at: u64,
    #[serde(default)]
    pub observed_at: Option<u64>,
    pub stale_after_secs: u64,
    #[serde(default)]
    pub last_error: Option<String>,
}

impl Snapshot {
    pub fn is_stale(&self, now: u64) -> bool {
        self.last_error.is_some()
            || now < self.last_success_at
            || self.observed_at.is_some_and(|observed| observed > now)
            || now.saturating_sub(self.observed_at.map_or(self.last_success_at, |observed| {
                observed.min(self.last_success_at)
            })) >= self.stale_after_secs
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotSet {
    pub schema_version: u32,
    pub snapshots: Vec<Snapshot>,
}

impl SnapshotSet {
    pub fn validate(&self) -> Result<()> {
        require(
            self.schema_version == 1,
            "snapshots.schema_version",
            "unsupported schema version",
        )?;
        require(
            self.snapshots.len() <= 256,
            "snapshots",
            "snapshot limit exceeded",
        )?;
        let mut keys = BTreeSet::new();
        for (i, snapshot) in self.snapshots.iter().enumerate() {
            let path = format!("snapshots[{i}]");
            require(
                valid_id(&snapshot.connection_id),
                format!("{path}.connection_id"),
                "invalid identifier",
            )?;
            snapshot.dataset.validate().map_err(|mut error| {
                error.path = format!("{path}.{}", error.path);
                error
            })?;
            require(
                keys.insert((&snapshot.connection_id, &snapshot.dataset.id)),
                &path,
                "duplicate connection/dataset key",
            )?;
            require(
                snapshot.stale_after_secs > 0,
                &path,
                "stale interval must be positive",
            )?;
            require(
                snapshot.last_error.as_ref().is_none_or(|s| s.len() <= 1024),
                &path,
                "error text byte limit exceeded",
            )?;
        }
        Ok(())
    }
}
