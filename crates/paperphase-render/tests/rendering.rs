use std::io::Cursor;

use paperphase_core::{Layout, Rect, SnapshotSet};
use paperphase_render::{DataState, Frame, RenderWarning, Renderer};
use serde_json::json;

fn layout() -> Layout {
    serde_json::from_value(json!({"schema_version":1,
        "display":{"id":"test","width":192,"height":96},
        "components":[{"id":"weather","rect":{"x":0,"y":0,"width":96,"height":96},"padding":4,"gap":2,"border":true,
            "blocks":[{"id":"value","font_size":20,"source":{"kind":"field","binding":{
                "connection_id":"home","dataset_id":"current","field_id":"temperature","decimals":1
            }}}]}]
    })).unwrap()
}

fn data() -> SnapshotSet {
    serde_json::from_value(json!({"schema_version":1,"snapshots":[{
        "connection_id":"home","last_success_at":100,"stale_after_secs":60,
        "dataset":{"schema_version":1,"id":"current","fields":[{"id":"temperature","kind":"number"}],"rows":[{"temperature":18.5}]}
    }]})).unwrap()
}

fn literal(text: &str, size: u16, overflow: &str) -> Layout {
    let mut value = serde_json::to_value(layout()).unwrap();
    value["components"][0]["padding"] = json!(0);
    value["components"][0]["border"] = json!(false);
    value["components"][0]["blocks"][0] = json!({"id":"text","font_size":size,"overflow":overflow,"source":{"kind":"literal","text":text}});
    serde_json::from_value(value).unwrap()
}

#[test]
fn clock_and_equivalent_literal_render_identical_pixels_without_a_data_band() {
    let mut value = serde_json::to_value(literal("", 20, "wrap")).unwrap();
    value["components"][0]["blocks"][0]["source"] = json!({"kind":"clock","clock":{"timezone":"Asia/Kolkata","content":"date_time","hour_cycle":"twelve","date_format":"iso"}});
    let scene: Layout = serde_json::from_value(value.clone()).unwrap();
    let at = 1_700_000_000;
    let rendered = Renderer::new()
        .unwrap()
        .render(&scene, &data(), at)
        .unwrap();
    let spec: paperphase_core::ClockSpec =
        serde_json::from_value(value["components"][0]["blocks"][0]["source"]["clock"].clone())
            .unwrap();
    let expected = Renderer::new()
        .unwrap()
        .render(&literal(&spec.format(at).unwrap(), 20, "wrap"), &data(), at)
        .unwrap();
    assert_eq!(rendered.frame.bits(), expected.frame.bits());
    assert_eq!(rendered.components[0].state, DataState::Fresh);
    let later = Renderer::new()
        .unwrap()
        .render(&scene, &data(), at + 60)
        .unwrap();
    assert!(
        rendered
            .frame
            .difference_bounds(&later.frame)
            .unwrap()
            .is_some()
    );
    value["components"][0]["blocks"][0]["source"]["clock"]["timezone"] = json!("Invalid/Zone");
    let invalid: Layout = serde_json::from_value(value).unwrap();
    assert!(
        invalid
            .validate()
            .unwrap_err()
            .path
            .ends_with("source.clock.timezone")
    );
}

#[test]
fn png_and_pbm_represent_exactly_the_same_odd_width_frame() {
    let mut scene = layout();
    scene.display.width = 197;
    scene.components[0].rect.width = 97;
    let rendered = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 101)
        .unwrap();
    let frame = rendered.frame;
    let mut png = Vec::new();
    frame.write_png(&mut png).unwrap();
    let mut decoder = png::Decoder::new(Cursor::new(png));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert_eq!(info.color_type, png::ColorType::Grayscale);
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let expected = if frame.is_black(x, y).unwrap() {
                0
            } else {
                255
            };
            assert_eq!(pixels[(y * frame.width() + x) as usize], expected);
        }
    }
    let mut pbm = Vec::new();
    frame.write_pbm(&mut pbm).unwrap();
    let header = format!("P4\n{} {}\n", frame.width(), frame.height());
    assert!(pbm.starts_with(header.as_bytes()));
    assert_eq!(&pbm[header.len()..], frame.bits());
    assert_eq!(frame.bits().len(), 25 * 96);
}

#[test]
fn large_glyphs_are_clipped_to_the_component_rectangle() {
    let scene = literal("MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM", 128, "clip");
    let rendered = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 101)
        .unwrap();
    assert!(
        rendered.components[0]
            .warnings
            .contains(&RenderWarning::Overflow)
    );
    assert!(rendered.frame.bits().iter().any(|byte| *byte != 0));
    for y in 0..96 {
        for x in 96..192 {
            assert_eq!(rendered.frame.is_black(x, y), Some(false));
        }
    }
}

#[test]
fn stale_sources_keep_the_same_content_and_change_only_the_status_band() {
    let scene = layout();
    let mut renderer = Renderer::new().unwrap();
    let fresh = renderer.render(&scene, &data(), 101).unwrap();
    let stale = renderer.render(&scene, &data(), 160).unwrap();
    assert_eq!(fresh.components[0].state, DataState::Fresh);
    assert_eq!(stale.components[0].state, DataState::Stale);
    for y in 0..74 {
        for x in 0..192 {
            assert_eq!(fresh.frame.is_black(x, y), stale.frame.is_black(x, y));
        }
    }
    assert_ne!(fresh.frame, stale.frame);
    let mut failed = data();
    failed.snapshots[0].last_error = Some("private diagnostic".into());
    assert_eq!(
        renderer.render(&scene, &failed, 101).unwrap().frame,
        stale.frame
    );
}

#[test]
fn binding_uses_connection_identity_and_not_just_dataset_name() {
    let scene = layout();
    let mut snapshots = data();
    let mut other = snapshots.snapshots[0].clone();
    other.connection_id = "work".into();
    other.dataset.rows[0].insert("temperature".into(), json!(99.0));
    snapshots.snapshots.push(other);
    let mut renderer = Renderer::new().unwrap();
    let before = renderer.render(&scene, &snapshots, 101).unwrap();
    snapshots.snapshots[1].dataset.rows[0].insert("temperature".into(), json!(12.3));
    assert_eq!(
        before.frame,
        renderer.render(&scene, &snapshots, 101).unwrap().frame
    );
    let mut changed = serde_json::to_value(scene).unwrap();
    changed["components"][0]["blocks"][0]["source"]["binding"]["connection_id"] = json!("work");
    let changed: Layout = serde_json::from_value(changed).unwrap();
    assert_ne!(
        before.frame,
        renderer.render(&changed, &snapshots, 101).unwrap().frame
    );
}

#[test]
fn absent_references_and_successful_empty_results_are_distinct() {
    let scene = layout();
    let mut renderer = Renderer::new().unwrap();
    let mut snapshots = data();
    snapshots.snapshots.clear();
    let result = renderer.render(&scene, &snapshots, 101).unwrap();
    assert_eq!(result.components[0].state, DataState::Unavailable);
    assert!(
        result.components[0]
            .warnings
            .contains(&RenderWarning::MissingDataset)
    );
    let mut snapshots = data();
    snapshots.snapshots[0].dataset.rows.clear();
    let result = renderer.render(&scene, &snapshots, 101).unwrap();
    assert_eq!(result.components[0].state, DataState::Fresh);
    assert!(result.components[0].warnings.is_empty());
    let mut snapshots = data();
    snapshots.snapshots[0].dataset.rows[0].insert("temperature".into(), json!(null));
    let result = renderer.render(&scene, &snapshots, 101).unwrap();
    assert_eq!(result.components[0].state, DataState::Unavailable);
    assert!(
        result.components[0]
            .warnings
            .contains(&RenderWarning::NullValue)
    );
}

#[test]
fn incompatible_formats_produce_a_component_warning() {
    let mut snapshots = data();
    snapshots.snapshots[0].dataset.fields[0].kind = paperphase_core::FieldKind::Boolean;
    snapshots.snapshots[0].dataset.rows[0].insert("temperature".into(), json!(true));
    let result = Renderer::new()
        .unwrap()
        .render(&layout(), &snapshots, 101)
        .unwrap();
    assert_eq!(result.components[0].state, DataState::Unavailable);
    assert!(
        result.components[0]
            .warnings
            .contains(&RenderWarning::IncompatibleFormat)
    );
}

#[test]
fn changes_include_the_previous_position_and_removed_content() {
    let mut scene = literal("Example", 20, "wrap");
    let mut renderer = Renderer::new().unwrap();
    let before = renderer.render(&scene, &data(), 101).unwrap();
    let identical = renderer.render(&scene, &data(), 101).unwrap();
    assert!(
        before
            .frame
            .difference_bounds(&identical.frame)
            .unwrap()
            .is_none()
    );
    scene.components[0].rect.x = 96;
    let after = renderer.render(&scene, &data(), 101).unwrap();
    let dirty = after
        .frame
        .difference_bounds(&before.frame)
        .unwrap()
        .unwrap();
    assert!(dirty.x < 96 && dirty.right() > 96);
    scene.components.clear();
    let empty = renderer.render(&scene, &data(), 101).unwrap();
    assert!(empty.frame.bits().iter().all(|byte| *byte == 0));
    assert!(
        empty
            .frame
            .difference_bounds(&after.frame)
            .unwrap()
            .is_some()
    );
    let other = Frame::blank(&paperphase_core::DisplaySpec {
        id: "other".into(),
        width: 16,
        height: 16,
    })
    .unwrap();
    assert!(empty.frame.difference_bounds(&other).is_err());
}

#[test]
fn wrapping_and_ellipsis_reflow_without_scaling_the_font() {
    let mut scene = literal("Words that wrap naturally across several lines", 20, "wrap");
    let mut renderer = Renderer::new().unwrap();
    let narrow = renderer.render(&scene, &data(), 101).unwrap();
    scene.components[0].rect.width = 192;
    let wide = renderer.render(&scene, &data(), 101).unwrap();
    let ink_below =
        |frame: &Frame| (32..96).any(|y| (0..96).any(|x| frame.is_black(x, y) == Some(true)));
    assert!(ink_below(&narrow.frame));
    assert_ne!(narrow.frame, wide.frame);
    let ellipsis = renderer
        .render(
            &literal(
                "Words that wrap naturally across several lines",
                20,
                "ellipsis",
            ),
            &data(),
            101,
        )
        .unwrap();
    assert!(
        ellipsis.components[0]
            .warnings
            .contains(&RenderWarning::Overflow)
    );
    assert!(!ink_below(&ellipsis.frame));
}

#[test]
fn unicode_fallback_is_reported_and_accents_are_preserved() {
    let mut renderer = Renderer::new().unwrap();
    let normal = renderer
        .render(&literal("Éireann · 16 °C", 16, "wrap"), &data(), 101)
        .unwrap();
    assert!(
        !normal.components[0]
            .warnings
            .contains(&RenderWarning::GlyphFallback)
    );
    let fallback = renderer
        .render(&literal("Missing: \u{10ffff}", 16, "wrap"), &data(), 101)
        .unwrap();
    assert!(
        fallback.components[0]
            .warnings
            .contains(&RenderWarning::GlyphFallback)
    );
}

#[test]
fn invalid_layout_is_rejected_before_rendering() {
    let mut scene = layout();
    let mut duplicate = scene.components[0].clone();
    duplicate.id = "second".into();
    scene.components.push(duplicate);
    let error = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 101)
        .err()
        .unwrap();
    assert!(error.to_string().contains("overlaps"));
    assert!(
        Rect {
            x: 0,
            y: 0,
            width: 32,
            height: 32
        }
        .contains(31, 31)
    );
    assert!(
        !Rect {
            x: 0,
            y: 0,
            width: 32,
            height: 32
        }
        .contains(32, 31)
    );
}

#[test]
fn measured_flow_boxes_preserve_pixels_when_converted_to_positioned_elements() {
    use paperphase_core::{Align, ContentLayout};
    let mut renderer = Renderer::new().unwrap();
    for alignment in [Align::Left, Align::Center, Align::Right] {
        for at in [101, 160] {
            let mut scene = layout();
            scene.components[0].gap = 8;
            let mut title = scene.components[0].blocks[0].clone();
            title.id = "title".into();
            title.source = paperphase_core::TextSource::Literal {
                text: "Égy\nDublin".into(),
            };
            title.font_size = 12;
            title.align = alignment;
            scene.components[0].blocks.insert(0, title);
            let before = renderer.render(&scene, &data(), at).unwrap();
            scene.components[0].content_layout = ContentLayout::Positioned;
            for (block, report) in scene.components[0]
                .blocks
                .iter_mut()
                .zip(&before.components[0].blocks)
            {
                block.rect = report.rect;
            }
            let after = renderer.render(&scene, &data(), at).unwrap();
            assert_eq!(before.frame, after.frame);
            assert_eq!(before.components[0].state, after.components[0].state);
        }
    }
}

#[test]
fn positioned_text_is_clipped_to_its_box_and_moving_it_clears_old_pixels() {
    use paperphase_core::ContentLayout;
    let mut scene = literal("MMMMMMMM", 32, "wrap");
    scene.components[0].content_layout = ContentLayout::Positioned;
    let area = Rect {
        x: 8,
        y: 8,
        width: 40,
        height: 24,
    };
    scene.components[0].blocks[0].rect = Some(area);
    let mut renderer = Renderer::new().unwrap();
    let before = renderer.render(&scene, &data(), 101).unwrap();
    assert!(
        before.components[0]
            .warnings
            .contains(&RenderWarning::Overflow)
    );
    assert!(before.frame.bits().iter().any(|byte| *byte != 0));
    for y in 0..96 {
        for x in 0..192 {
            if !area.contains(x, y) {
                assert_eq!(before.frame.is_black(x as u32, y as u32), Some(false));
            }
        }
    }
    scene.components[0].blocks[0].rect.as_mut().unwrap().x = 56;
    let after = renderer.render(&scene, &data(), 101).unwrap();
    for y in 0..96 {
        for x in 0..56 {
            assert_eq!(after.frame.is_black(x, y), Some(false));
        }
    }
    let dirty = before
        .frame
        .difference_bounds(&after.frame)
        .unwrap()
        .unwrap();
    assert!(dirty.x < 48 && dirty.right() > 56);
    let first = scene.components[0].blocks[0].clone();
    let mut overlapping = first;
    overlapping.id = "overlapping".into();
    scene.components[0].blocks.push(overlapping);
    assert_eq!(
        renderer.render(&scene, &data(), 101).unwrap().frame.bits(),
        after.frame.bits()
    );
}

#[test]
fn flow_reports_identify_elements_hidden_below_the_content_area() {
    let mut scene = literal("A", 128, "clip");
    let mut hidden = scene.components[0].blocks[0].clone();
    hidden.id = "hidden".into();
    scene.components[0].blocks.push(hidden);
    let result = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 101)
        .unwrap();
    assert!(result.components[0].blocks[0].rect.is_some());
    assert!(result.components[0].blocks[1].rect.is_none());
}

#[test]
fn local_weather_symbols_use_the_bundled_monochrome_font() {
    let result = Renderer::new()
        .unwrap()
        .render(&literal("☀ ☾ ☁ ≋ ☂ ❄ ⚡ ?", 24, "wrap"), &data(), 101)
        .unwrap();
    assert!(
        !result.components[0]
            .warnings
            .contains(&RenderWarning::GlyphFallback)
    );
}

#[test]
fn tight_positioned_text_only_warns_when_visible_ink_is_cut_off() {
    use paperphase_core::ContentLayout;
    let mut renderer = Renderer::new().unwrap();
    for text in ["Dublin", "Partly cloudy", "Feels Like", "gj"] {
        let mut scene = literal(text, 16, "wrap");
        scene.components[0].content_layout = ContentLayout::Positioned;
        scene.components[0].blocks[0].rect = Some(Rect {
            x: 0,
            y: 0,
            width: 96,
            height: 90,
        });
        let roomy = renderer.render(&scene, &data(), 100).unwrap();
        let ink_height = (0..90)
            .filter(|y| (0..96).any(|x| roomy.frame.is_black(x, *y).unwrap()))
            .max()
            .unwrap()
            + 1;
        assert!(
            roomy.components[0].blocks[0]
                .content_size
                .as_ref()
                .unwrap()
                .height
                > ink_height
        );
        scene.components[0].blocks[0].rect.as_mut().unwrap().height = ink_height;
        let tight = renderer.render(&scene, &data(), 100).unwrap();
        assert_eq!(tight.frame.bits(), roomy.frame.bits(), "{text}");
        assert!(!tight.components[0].blocks[0].overflow, "{text}");
        assert!(
            !tight.components[0]
                .warnings
                .contains(&RenderWarning::Overflow),
            "{text}"
        );
        scene.components[0].blocks[0].rect.as_mut().unwrap().height = ink_height - 1;
        let clipped = renderer.render(&scene, &data(), 100).unwrap();
        assert_ne!(clipped.frame.bits(), roomy.frame.bits(), "{text}");
        assert!(clipped.components[0].blocks[0].overflow, "{text}");
        assert!(
            clipped.components[0]
                .warnings
                .contains(&RenderWarning::Overflow),
            "{text}"
        );
    }
}

#[test]
fn overlapping_items_render_within_their_shared_component() {
    use paperphase_core::ContentLayout;
    let mut scene = literal("FIRST", 20, "wrap");
    scene.components[0].content_layout = ContentLayout::Positioned;
    scene.components[0].blocks[0].rect = Some(Rect {
        x: 0,
        y: 0,
        width: 90,
        height: 32,
    });
    let first = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 100)
        .unwrap();
    let mut second = scene.components[0].blocks[0].clone();
    second.id = "second".into();
    second.source = paperphase_core::TextSource::Literal {
        text: "SECOND".into(),
    };
    second.rect.as_mut().unwrap().y = 12;
    scene.components[0].blocks = vec![second.clone()];
    let other = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 100)
        .unwrap();
    scene.components[0].blocks.insert(
        0,
        literal("FIRST", 20, "wrap")
            .components
            .remove(0)
            .blocks
            .remove(0),
    );
    scene.components[0].blocks[0].rect = Some(Rect {
        x: 0,
        y: 0,
        width: 90,
        height: 32,
    });
    let both = Renderer::new()
        .unwrap()
        .render(&scene, &data(), 100)
        .unwrap();
    for y in 0..scene.display.height {
        for x in 0..scene.display.width {
            assert_eq!(
                both.frame.is_black(x, y).unwrap(),
                first.frame.is_black(x, y).unwrap() || other.frame.is_black(x, y).unwrap()
            );
        }
    }
}

#[test]
fn old_layouts_default_to_bold_and_regular_keeps_its_own_glyphs() {
    let mut scene = literal("Meeting", 18, "clip");
    let mut renderer = Renderer::new().unwrap();
    let bold = renderer.render(&scene, &data(), 101).unwrap().frame;
    scene.components[0].blocks[0].font_weight = paperphase_core::FontWeight::Regular;
    let regular = renderer.render(&scene, &data(), 101).unwrap().frame;
    let ink =
        |frame: &paperphase_render::Frame| frame.bits().iter().map(|b| b.count_ones()).sum::<u32>();
    assert!(ink(&bold) > ink(&regular));
    scene.components[0].blocks[0].font_weight = paperphase_core::FontWeight::Bold;
    assert_eq!(renderer.render(&scene, &data(), 101).unwrap().frame, bold);
}

#[test]
fn qr_modules_have_integral_scale_and_a_white_border_and_never_draw_clipped() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let mut scene = layout();
    let component = &mut scene.components[0];
    component.padding = 0;
    component.border = false;
    component.blocks[0].source = serde_json::from_value(json!({
        "kind":"qr_code", "size":60,
        "binding":{"connection_id":"home", "dataset_id":"current", "field_id":"temperature"}
    }))
    .unwrap();
    let mut snapshots = data();
    let dataset = &mut snapshots.snapshots[0].dataset;
    dataset.fields[0].kind = paperphase_core::FieldKind::Text;
    let mut bits = vec![0u8; (21_usize * 21).div_ceil(8)];
    bits[0] = 0x80;
    dataset.rows[0].insert(
        "temperature".into(),
        json!(format!("21:{}", STANDARD.encode(bits))),
    );
    let mut renderer = Renderer::new().unwrap();
    let ready = renderer.render(&scene, &snapshots, 101).unwrap();
    assert!(ready.text.contains("QR code"));
    assert!(!ready.text.contains("21:"));
    for y in 0..60 {
        for x in 0..60 {
            assert_eq!(
                ready.frame.is_black(x, y),
                Some((9..11).contains(&x) && (9..11).contains(&y))
            );
        }
    }
    scene.components[0].rect.width = 59;
    let clipped = renderer.render(&scene, &snapshots, 101).unwrap();
    assert!(
        clipped.components[0]
            .warnings
            .contains(&RenderWarning::Overflow)
    );
    assert_eq!(clipped.frame.is_black(9, 9), Some(false));
}

fn inversion_scene(inverted: bool) -> Layout {
    let mut value = serde_json::to_value(layout()).unwrap();
    // Unaligned edges exercise the partial head and tail bytes of each row.
    value["components"][0]["rect"] = json!({"x":5,"y":3,"width":83,"height":90});
    value["components"][0]["inverted"] = json!(inverted);
    value["components"].as_array_mut().unwrap().push(json!({
        "id":"note","rect":{"x":100,"y":0,"width":92,"height":96},"padding":4,"gap":2,"border":true,
        "blocks":[{"id":"text","font_size":14,"source":{"kind":"literal","text":"Neighbour"}}]
    }));
    serde_json::from_value(value).unwrap()
}

#[test]
fn inverted_component_flips_exactly_its_rectangle_including_the_status_band() {
    let stale_at = 1_000;
    let normal = Renderer::new()
        .unwrap()
        .render(&inversion_scene(false), &data(), stale_at)
        .unwrap();
    let inverted = Renderer::new()
        .unwrap()
        .render(&inversion_scene(true), &data(), stale_at)
        .unwrap();
    assert_eq!(inverted.components[0].state, DataState::Stale);
    assert_eq!(normal.text, inverted.text);
    let rect = Rect {
        x: 5,
        y: 3,
        width: 83,
        height: 90,
    };
    for y in 0..96 {
        for x in 0..192 {
            let before = normal.frame.is_black(x, y).unwrap();
            let after = inverted.frame.is_black(x, y).unwrap();
            if rect.contains(i64::from(x), i64::from(y)) {
                assert_ne!(before, after, "pixel {x},{y} inside was not flipped");
            } else {
                assert_eq!(before, after, "pixel {x},{y} outside changed");
            }
        }
    }
    assert_eq!(
        inverted.frame.difference_bounds(&normal.frame).unwrap(),
        Some(rect)
    );
    let mut png = Vec::new();
    inverted.frame.write_png(&mut png).unwrap();
    assert!(!png.is_empty());
}

#[test]
fn inversion_is_omitted_when_false_and_old_layouts_load_upright() {
    let scene = inversion_scene(false);
    assert!(!scene.components[0].inverted);
    let saved = serde_json::to_value(&scene).unwrap();
    assert!(saved["components"][0].get("inverted").is_none());
    let saved = serde_json::to_value(inversion_scene(true)).unwrap();
    assert_eq!(saved["components"][0]["inverted"], json!(true));
}

#[test]
fn display_inversion_flips_every_pixel_and_inverted_components_keep_their_contrast() {
    let at = 1_000;
    let render = |display: bool, component: bool| {
        let mut scene = inversion_scene(component);
        scene.inverted = display;
        Renderer::new()
            .unwrap()
            .render(&scene, &data(), at)
            .unwrap()
    };
    let upright = render(false, false);
    let screen = render(true, false);
    let both = render(true, true);
    let rect = Rect {
        x: 5,
        y: 3,
        width: 83,
        height: 90,
    };
    for y in 0..96 {
        for x in 0..192 {
            let plain = upright.frame.is_black(x, y).unwrap();
            assert_ne!(plain, screen.frame.is_black(x, y).unwrap());
            // An inverted component on an inverted display reads black on white.
            let expected = if rect.contains(i64::from(x), i64::from(y)) {
                plain
            } else {
                !plain
            };
            assert_eq!(both.frame.is_black(x, y).unwrap(), expected, "{x},{y}");
        }
    }
    assert_eq!(upright.text, both.text);
    let saved = serde_json::to_value(inversion_scene(false)).unwrap();
    assert!(saved.get("inverted").is_none());
}

fn empty() -> SnapshotSet {
    serde_json::from_value(json!({"schema_version":1,"snapshots":[]})).unwrap()
}

#[test]
fn analog_clock_points_its_hands_and_stays_inside_its_block() {
    let scene: Layout = serde_json::from_value(json!({"schema_version":1,
        "display":{"id":"test","width":240,"height":240},
        "components":[{"id":"clock","rect":{"x":20,"y":20,"width":200,"height":200},"padding":0,"gap":0,
            "content_layout":"positioned",
            "blocks":[{"id":"face","font_size":14,"rect":{"x":0,"y":0,"width":200,"height":200},
                "source":{"kind":"analog_clock","timezone":"UTC"}}]}]
    }))
    .unwrap();
    // 03:00 UTC: the hour hand points at 3, the minute hand at 12.
    let rendered = Renderer::new()
        .unwrap()
        .render(&scene, &empty(), 3 * 3600)
        .unwrap();
    let black = |x: u32, y: u32| rendered.frame.is_black(x, y).unwrap();
    let (cx, cy) = (120, 120);
    assert!(black(cx + 35, cy), "hour hand towards 3");
    assert!(black(cx, cy - 60), "minute hand towards 12");
    assert!(!black(cx - 35, cy), "nothing towards 9");
    assert!(!black(cx, cy + 60), "nothing towards 6");
    assert!(black(cx, 21), "rim at the top");
    for y in 0..240 {
        for x in 0..240 {
            if !(20..220).contains(&x) || !(20..220).contains(&y) {
                assert!(!black(x, y), "{x},{y} outside the block");
            }
        }
    }
    assert_eq!(rendered.text, "03:00");
    assert!(rendered.components[0].warnings.is_empty());

    // 09:30: the hour hand sits halfway between 9 and 10, the minute hand at 6.
    let rendered = Renderer::new()
        .unwrap()
        .render(&scene, &empty(), 9 * 3600 + 30 * 60)
        .unwrap();
    let black = |x: u32, y: u32| rendered.frame.is_black(x, y).unwrap();
    assert!(black(cx, cy + 60), "minute hand towards 6");
    assert!(!black(cx, cy - 60), "minute hand left 12");
    // 9:30 is 285° clockwise from 12: left and slightly up.
    assert!(black(cx - 33, cy - 9), "hour hand between 9 and 10");
}
