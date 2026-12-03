use paperphase_core::{Layout, RefreshHint};
use std::collections::BTreeMap;

fn scene() -> Layout {
    serde_json::from_str(include_str!("../../../examples/simulator/rotation.json")).unwrap()
}

#[test]
fn one_area_resolves_one_independent_item_without_moving_pinned_content() {
    let mut layout = scene();
    layout.validate().unwrap();
    layout.components[0].refresh_hint = RefreshHint::Partial;
    let selected = BTreeMap::from([("news".into(), "world".into())]);
    let resolved = layout.resolve_rotations(&selected).unwrap();
    resolved.validate().unwrap();
    let item = &resolved.components[0];
    assert_eq!(item.id, "news");
    assert_eq!(item.rect.x, 8);
    assert_eq!(item.rect.y, 8);
    assert_eq!(item.rect.width, 128);
    assert_eq!(item.rect.height, 96);
    assert!(item.rotation.is_none());
    assert_eq!(item.refresh_hint, RefreshHint::Partial);
    assert_eq!(resolved.components[1].rect, layout.components[1].rect);
    assert!(layout.components[0].rotation.is_some());
    layout.components[0].rotation.as_mut().unwrap().members[1].refresh_hint = RefreshHint::Full;
    assert_eq!(
        layout.resolve_rotations(&selected).unwrap().components[0].refresh_hint,
        RefreshHint::Full
    );
}

#[test]
fn inactive_items_are_validated_and_cannot_escape_the_shared_rectangle() {
    let mut layout = scene();
    layout.components[0].rotation.as_mut().unwrap().members[1]
        .rect
        .width = 161;
    assert!(layout.validate().is_err());
    let mut layout = scene();
    layout.components[0].rotation.as_mut().unwrap().members[2].blocks[0].font_size = 1;
    assert!(layout.resolve_rotations(&BTreeMap::new()).is_err());
    let mut layout = scene();
    let nested = layout.components[0].rotation.clone();
    layout.components[0].rotation.as_mut().unwrap().members[0].rotation = nested;
    assert!(layout.validate().unwrap_err().message.contains("nested"));
    let mut layout = scene();
    layout.components[0]
        .rotation
        .as_mut()
        .unwrap()
        .paused_member = Some("missing".into());
    assert!(layout.validate().is_err());
}

#[test]
fn area_owns_space_and_all_inactive_text_counts_towards_the_budget() {
    let mut layout = scene();
    layout.components[1].rect.x = 144; // overlaps reserved area, outside the smaller member
    assert!(layout.validate().is_err());
    let mut layout = scene();
    for item in &mut layout.components[0].rotation.as_mut().unwrap().members {
        let mut block = item.blocks[0].clone();
        block.source = paperphase_core::TextSource::Literal {
            text: "x".repeat(4096),
        };
        item.blocks = (0..8)
            .map(|index| {
                let mut block = block.clone();
                block.id = format!("text-{index}");
                block
            })
            .collect();
    }
    assert!(
        layout
            .validate()
            .unwrap_err()
            .message
            .contains("text byte limit")
    );
    let layout = scene();
    assert!(
        layout
            .resolve_rotations(&BTreeMap::from([("pinned".into(), "world".into())]))
            .is_err()
    );
}

#[test]
fn scheduled_pages_share_space_keep_pins_and_handle_midnight_and_dst() {
    let mut scene = scene();
    let mut second = scene.components[0].clone();
    second.id = "second".into();
    scene.components.push(second);
    let first = scene.components[0].id.clone();
    scene.pages=serde_json::from_value(serde_json::json!([
        {"id":"night","name":"Overnight","dwell_secs":300,"components":[first],"window":{"timezone":"Europe/Dublin","start":"22:00","end":"02:00"}},
        {"id":"day","name":"Daytime","dwell_secs":300,"components":["second"],"window":{"timezone":"Europe/Dublin","start":"07:00","end":"10:00"}}
    ])).unwrap();
    let at = |s: &str| chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp() as u64;
    let visible = |s: &str| {
        scene
            .resolve_at(&BTreeMap::new(), at(s))
            .unwrap()
            .components
            .into_iter()
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    // Both occurrences of 01:30 local on the autumn clock change.
    for utc in ["2026-10-25T00:30:00Z", "2026-10-25T01:30:00Z"] {
        assert!(visible(utc).contains(&first));
    }
    assert_eq!(visible("2026-10-25T02:00:00Z").len(), 1);
    assert!(visible("2026-10-25T07:00:00Z").contains(&"second".into()));
    assert_eq!(visible("2026-10-25T10:00:00Z").len(), 1);
    scene.pages[1].components.clear(); // the overlapping second component is now pinned
    assert!(scene.validate().is_err());
}

#[test]
fn rotating_area_cannot_be_inverted_but_its_items_can() {
    let mut layout = scene();
    layout.components[0].inverted = true;
    assert!(
        layout
            .validate()
            .unwrap_err()
            .message
            .contains("members' content and appearance")
    );
    let mut layout = scene();
    layout.components[0].rotation.as_mut().unwrap().members[0].inverted = true;
    layout.validate().unwrap();
    let resolved = layout.resolve_rotations(&BTreeMap::new()).unwrap();
    assert!(resolved.components[0].inverted);
}
