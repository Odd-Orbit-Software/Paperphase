//! Presentation deadlines belong to acknowledged images, never provider polling.
use std::{collections::BTreeMap, time::Duration};

use paperphase_core::{Layout, PAGE_SELECTION, Rotation};
use serde::Serialize;
use tokio::time::Instant;

#[derive(Default)]
pub(super) struct Runtime {
    shown: BTreeMap<String, Shown>,
    epoch: u64,
}

struct Shown {
    member: String,
    since: Instant,
    paused: bool,
}

#[derive(Serialize)]
pub(super) struct Status {
    component_id: String,
    shown_member: Option<String>,
    candidate_member: String,
    paused: bool,
    count: usize,
    next_in_ms: Option<u128>,
}

fn first(rotation: &Rotation) -> &str {
    rotation
        .paused_member
        .as_deref()
        .unwrap_or(&rotation.members[0].id)
}

impl Runtime {
    #[cfg(test)]
    pub fn age_for_test(&mut self, seconds: u64) {
        for shown in self.shown.values_mut() {
            shown.since -= Duration::from_secs(seconds);
        }
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn shown_page(&self) -> Option<&str> {
        self.shown.get(PAGE_SELECTION).map(|p| p.member.as_str())
    }

    fn select_page<'a>(&self, layout: &'a Layout, now: Instant, wall: u64) -> &'a str {
        let pages = &layout.pages;
        let shown = self.shown.get(PAGE_SELECTION);
        let index = shown.and_then(|s| pages.iter().position(|p| p.id == s.member));
        if let (Some(shown), Some(i)) = (shown, index) {
            let page = &pages[i];
            if page.eligible(wall)
                && now < shown.since + Duration::from_secs(u64::from(page.dwell_secs))
            {
                return &page.id;
            }
        }
        let start = index.map_or(0, |i| i + 1);
        (0..pages.len())
            .map(|offset| &pages[(start + offset) % pages.len()])
            .find(|p| p.eligible(wall))
            .map_or("", |p| p.id.as_str())
    }

    pub fn selection(&self, layout: &Layout, now: Instant, wall: u64) -> BTreeMap<String, String> {
        let page = self.select_page(layout, now, wall);
        let mut selected: BTreeMap<_, _> = layout
            .components
            .iter()
            .filter_map(|component| {
                if layout.page_for(&component.id).is_some_and(|p| p != page) {
                    return None;
                }
                let rotation = component.rotation.as_ref()?;
                let shown = self.shown.get(&component.id);
                let index = shown.and_then(|shown| {
                    rotation
                        .members
                        .iter()
                        .position(|member| member.id == shown.member)
                });
                let member = if rotation.paused {
                    rotation
                        .paused_member
                        .as_deref()
                        .or_else(|| index.map(|index| rotation.members[index].id.as_str()))
                        .unwrap_or_else(|| first(rotation))
                } else if let (Some(shown), Some(index)) = (shown, index) {
                    if !shown.paused
                        && rotation.members.len() > 1
                        && now
                            >= shown.since + Duration::from_secs(u64::from(rotation.interval_secs))
                    {
                        &rotation.members[(index + 1) % rotation.members.len()].id
                    } else {
                        &rotation.members[index].id
                    }
                } else {
                    first(rotation)
                };
                Some((component.id.clone(), member.to_owned()))
            })
            .collect();
        if !layout.pages.is_empty() {
            selected.insert(PAGE_SELECTION.into(), page.into());
        }
        selected
    }

    pub fn due(&self, layout: &Layout, now: Instant, wall: u64) -> bool {
        self.selection(layout, now, wall)
            .iter()
            .any(|(area, member)| {
                let paused = layout
                    .components
                    .iter()
                    .find(|c| &c.id == area)
                    .and_then(|c| c.rotation.as_ref())
                    .is_some_and(|r| r.paused);
                self.shown
                    .get(area)
                    .is_none_or(|shown| &shown.member != member || shown.paused != paused)
            })
    }

    /// Also used for a logical transition whose pixels match the completed image.
    pub fn acknowledge(
        &mut self,
        layout: &Layout,
        selected: &BTreeMap<String, String>,
        now: Instant,
    ) {
        if let Some(page) = selected.get(PAGE_SELECTION) {
            if self.shown_page() != Some(page.as_str()) {
                self.shown.insert(
                    PAGE_SELECTION.into(),
                    Shown {
                        member: page.clone(),
                        since: now,
                        paused: false,
                    },
                );
                self.epoch = self.epoch.wrapping_add(1);
            }
            self.shown
                .retain(|id, _| id == PAGE_SELECTION || selected.contains_key(id));
        }
        for component in &layout.components {
            let Some(rotation) = &component.rotation else {
                continue;
            };
            let Some(member) = selected.get(&component.id) else {
                continue;
            };
            match self.shown.get_mut(&component.id) {
                Some(shown) => {
                    let reset = shown.member != *member || (shown.paused && !rotation.paused);
                    let changed = reset || shown.paused != rotation.paused;
                    if reset {
                        shown.since = now;
                    }
                    shown.member = member.clone();
                    shown.paused = rotation.paused;
                    if changed {
                        self.epoch = self.epoch.wrapping_add(1);
                    }
                }
                None => {
                    self.shown.insert(
                        component.id.clone(),
                        Shown {
                            member: member.clone(),
                            since: now,
                            paused: rotation.paused,
                        },
                    );
                    self.epoch = self.epoch.wrapping_add(1);
                }
            }
        }
    }

    pub fn retain(&mut self, layout: &Layout) {
        let before = self.shown.len();
        self.shown.retain(|id, _| {
            (id == PAGE_SELECTION && !layout.pages.is_empty())
                || layout
                    .components
                    .iter()
                    .any(|c| &c.id == id && c.rotation.is_some())
        });
        if before != self.shown.len() {
            self.epoch = self.epoch.wrapping_add(1);
        }
    }

    pub fn status(&self, layout: &Layout, now: Instant, wall: u64) -> Vec<Status> {
        let selection = self.selection(layout, now, wall);
        layout
            .components
            .iter()
            .filter_map(|component| {
                let rotation = component.rotation.as_ref()?;
                let shown = self.shown.get(&component.id);
                let next_in_ms = shown
                    .filter(|shown| {
                        !rotation.paused
                            && !shown.paused
                            && rotation.members.len() > 1
                            && rotation
                                .members
                                .iter()
                                .any(|member| member.id == shown.member)
                    })
                    .map(|shown| {
                        (shown.since + Duration::from_secs(u64::from(rotation.interval_secs)))
                            .saturating_duration_since(now)
                            .as_millis()
                    });
                Some(Status {
                    component_id: component.id.clone(),
                    shown_member: shown.map(|s| s.member.clone()),
                    candidate_member: selection.get(&component.id)?.clone(),
                    paused: rotation.paused,
                    count: rotation.members.len(),
                    next_in_ms,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Layout {
        serde_json::from_str(include_str!("../../../../examples/simulator/rotation.json")).unwrap()
    }
    fn choice(runtime: &Runtime, layout: &Layout, at: Instant) -> String {
        runtime.selection(layout, at, 0)["news"].clone()
    }

    #[test]
    fn page_dwell_starts_at_success_and_expired_windows_leave_only_pins() {
        let mut layout = scene();
        layout.pages=serde_json::from_value(serde_json::json!([
            {"id":"morning","name":"Morning","dwell_secs":10,"components":["news"],"window":{"timezone":"UTC","start":"00:00","end":"01:00"}},
            {"id":"travel","name":"Travel","dwell_secs":20,"components":[],"window":{"timezone":"UTC","start":"00:00","end":"01:00"}}
        ])).unwrap();
        let now = Instant::now();
        let mut runtime = Runtime::default();
        let first = runtime.selection(&layout, now, 0);
        assert_eq!(first[PAGE_SELECTION], "morning");
        runtime.acknowledge(&layout, &first, now);
        let after = now + Duration::from_secs(12);
        let next = runtime.selection(&layout, after, 12);
        assert_eq!(next[PAGE_SELECTION], "travel");
        assert!(!next.contains_key("news"));
        assert_eq!(runtime.shown_page(), Some("morning"));
        runtime.acknowledge(&layout, &next, after);
        assert_eq!(
            runtime.selection(&layout, after + Duration::from_secs(19), 31)[PAGE_SELECTION],
            "travel"
        );
        let closed = runtime.selection(&layout, after, 3600);
        assert_eq!(closed[PAGE_SELECTION], "");
        assert_eq!(
            layout.resolve_rotations(&closed).unwrap().components.len(),
            1
        );
    }

    #[test]
    fn dwell_begins_on_ack_and_other_updates_never_restart_it() {
        let layout = scene();
        let now = Instant::now();
        let mut runtime = Runtime::default();
        let selected = runtime.selection(&layout, now, 0);
        assert!(runtime.status(&layout, now, 0)[0].shown_member.is_none());
        runtime.acknowledge(&layout, &selected, now);
        assert_eq!(
            choice(&runtime, &layout, now + Duration::from_secs(299)),
            "local"
        );
        let selected = runtime.selection(&layout, now + Duration::from_secs(300), 0);
        assert_eq!(selected["news"], "world");
        assert_eq!(
            choice(&runtime, &layout, now + Duration::from_secs(3600)),
            "world"
        );
        runtime.acknowledge(&layout, &selected, now + Duration::from_secs(3600));
        runtime.acknowledge(&layout, &selected, now + Duration::from_secs(3700)); // data/maintenance of same item
        assert_eq!(
            choice(&runtime, &layout, now + Duration::from_secs(3899)),
            "world"
        );
        assert_eq!(
            choice(&runtime, &layout, now + Duration::from_secs(3900)),
            "culture"
        );
    }

    #[test]
    fn pause_resume_and_membership_changes_have_no_missed_transition_backlog() {
        let mut layout = scene();
        let now = Instant::now();
        let mut runtime = Runtime::default();
        runtime.acknowledge(&layout, &runtime.selection(&layout, now, 0), now);
        let rotation = layout.components[0].rotation.as_mut().unwrap();
        rotation.paused = true;
        rotation.paused_member = Some("local".into());
        runtime.acknowledge(&layout, &runtime.selection(&layout, now, 0), now);
        assert_eq!(
            choice(&runtime, &layout, now + Duration::from_secs(86400)),
            "local"
        );
        layout.components[0].rotation.as_mut().unwrap().paused = false;
        let resumed = now + Duration::from_secs(86400);
        runtime.acknowledge(&layout, &runtime.selection(&layout, resumed, 0), resumed);
        assert_eq!(
            choice(&runtime, &layout, resumed + Duration::from_secs(299)),
            "local"
        );
        assert_eq!(
            choice(&runtime, &layout, resumed + Duration::from_secs(300)),
            "world"
        );
        layout.components[0]
            .rotation
            .as_mut()
            .unwrap()
            .members
            .remove(1);
        assert_eq!(
            choice(&runtime, &layout, resumed + Duration::from_secs(300)),
            "culture"
        );
    }
}
