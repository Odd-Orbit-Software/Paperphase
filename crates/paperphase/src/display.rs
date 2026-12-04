//! Refresh decisions and backend execution.
pub(crate) mod driver;
use std::time::Duration;

use anyhow::Result;
use paperphase_core::{Layout, Rect, RefreshHint, RefreshPolicy};
use paperphase_render::Frame;
use serde::Serialize;
use tokio::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Profile {
    pub id: &'static str,
    pub partial: bool,
    pub align_x: u32,
    pub align_y: u32,
    /// Spacing for full refreshes. Partial-capable profiles measure it from the
    /// previous full refresh, others from any operation.
    pub min_interval_ms: u64,
    /// Spacing for partial updates, measured from any operation.
    pub min_partial_interval_ms: u64,
    /// Per-component update interval when a component sets none. Zero updates
    /// as soon as the profile spacing allows.
    pub default_update_secs: u32,
    /// Partial updates any one component may receive before a full refresh.
    pub max_partials: u32,
    pub max_full_age_secs: u64,
    pub max_partial_area_percent: u32,
    pub min_retry_ms: u64,
    pub scheduled_full: bool,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: "software-simulator",
            partial: true,
            align_x: 8,
            align_y: 1,
            min_interval_ms: 250,
            min_partial_interval_ms: 250,
            default_update_secs: 0,
            max_partials: 20,
            max_full_age_secs: 7200,
            max_partial_area_percent: 60,
            min_retry_ms: 0,
            scheduled_full: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    Partial,
    Full,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Reason {
    ChangedArea,
    PartialUnsupported,
    UnknownBaseline,
    ComponentRequest,
    PartialLimit,
    MaintenanceDue,
    LargeArea,
    DisplayInverted,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Plan {
    pub mode: Mode,
    pub reason: Reason,
    pub region: Rect,
    pub dirty: Option<Rect>,
    /// Components whose pixels this operation changes.
    #[serde(skip)]
    pub areas: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Operation {
    #[serde(flatten)]
    pub plan: Plan,
    pub revision: u64,
}

pub(crate) struct Controller {
    pub profile: Profile,
    pub baseline_known: bool,
    /// The highest partial count of any one component since the last full refresh.
    pub partials: u32,
    /// Partial updates per component since the last full refresh.
    pub area_partials: std::collections::BTreeMap<String, u32>,
    pub last_full: Instant,
    pub last_completed: Option<Instant>,
    pub retry_at: Option<Instant>,
    /// A one-shot request from Refresh display, startup, or update maintenance.
    pub expedite_pending: bool,
    pub failures: u32,
    pub active: Option<Operation>,
    pub completed: Option<Operation>,
    // Deterministic driver fault injection, reachable only from Rust tests.
    #[cfg(test)]
    pub fail_next: bool,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            profile: Profile::default(),
            baseline_known: true,
            partials: 0,
            area_partials: Default::default(),
            last_full: Instant::now(),
            last_completed: None,
            retry_at: None,
            expedite_pending: false,
            failures: 0,
            active: None,
            completed: None,
            #[cfg(test)]
            fail_next: false,
        }
    }

    pub fn ready_at(&self, policy: &RefreshPolicy, now: Instant, mode: Mode) -> Instant {
        if self.expedite_pending && self.profile.partial {
            return self.retry_at.unwrap_or(now).max(now);
        }
        let requested = if self.expedite_pending
            || self.maintenance_reason(policy, now).is_some()
            || (self.profile.scheduled_full && !self.baseline_known)
        {
            0 // Owner throttling cannot postpone a due screen-health operation.
        } else {
            policy.min_interval_ms
        };
        let retry = self.retry_at.unwrap_or(now);
        let Some(last) = self.last_completed else {
            return now.max(retry);
        };
        let ready = if !self.profile.partial {
            last + Duration::from_millis(requested.max(self.profile.min_interval_ms))
        } else {
            let after_any =
                last + Duration::from_millis(requested.max(self.profile.min_partial_interval_ms));
            match mode {
                Mode::Partial => after_any,
                Mode::Full => after_any
                    .max(self.last_full + Duration::from_millis(self.profile.min_interval_ms)),
            }
        };
        ready.max(retry)
    }

    /// A physical health deadline is independent of incoming content changes.
    pub fn maintenance_deadline(&self, policy: &RefreshPolicy) -> Option<Instant> {
        if !self.profile.scheduled_full || !self.baseline_known {
            return None;
        }
        if self.partials > 0
            && self.partials >= policy.full_after_partials.min(self.profile.max_partials)
        {
            return self.last_completed;
        }
        Some(
            self.last_full
                + Duration::from_secs(policy.full_after_secs.min(self.profile.max_full_age_secs)),
        )
    }

    pub fn maintenance_reason(&self, policy: &RefreshPolicy, now: Instant) -> Option<Reason> {
        self.maintenance_deadline(policy)
            .filter(|deadline| now >= *deadline)
            .map(|_| {
                if self.partials > 0
                    && self.partials >= policy.full_after_partials.min(self.profile.max_partials)
                {
                    Reason::PartialLimit
                } else {
                    Reason::MaintenanceDue
                }
            })
    }

    pub fn plan(
        &self,
        previous: &Frame,
        desired: &Frame,
        old: &Layout,
        new: &Layout,
        policy: &RefreshPolicy,
        now: Instant,
    ) -> Result<Option<Plan>> {
        let dirty = desired.difference_bounds(previous)?;
        let maintenance = self.maintenance_reason(policy, now);
        if dirty.is_none() && self.baseline_known && maintenance.is_none() {
            return Ok(None);
        }
        let full = Rect {
            x: 0,
            y: 0,
            width: desired.width(),
            height: desired.height(),
        };
        let dirty_region = dirty.unwrap_or(full);
        let aligned = Rect {
            x: dirty_region.x / self.profile.align_x * self.profile.align_x,
            y: dirty_region.y / self.profile.align_y * self.profile.align_y,
            width: 0,
            height: 0,
        };
        let aligned = Rect {
            width: ((dirty_region.right() as u32).div_ceil(self.profile.align_x)
                * self.profile.align_x)
                .min(full.width)
                - aligned.x,
            height: ((dirty_region.bottom() as u32).div_ceil(self.profile.align_y)
                * self.profile.align_y)
                .min(full.height)
                - aligned.y,
            ..aligned
        };
        let reason = if !self.baseline_known {
            Some(Reason::UnknownBaseline)
        } else if maintenance.is_some() {
            maintenance
        } else if !self.profile.partial {
            Some(Reason::PartialUnsupported)
        } else if old.inverted != new.inverted {
            Some(Reason::DisplayInverted)
        } else if new.components.iter().any(|c| {
            c.refresh_hint == RefreshHint::Full
                && changed_inside(previous, desired, c.rect, dirty_region)
        }) || old.components.iter().any(|c| {
            c.refresh_hint == RefreshHint::Full
                && changed_inside(previous, desired, c.rect, dirty_region)
                && !new
                    .components
                    .iter()
                    .any(|next| next.id == c.id && next.rect == c.rect)
        }) {
            Some(Reason::ComponentRequest)
        } else if self.partials >= policy.full_after_partials.min(self.profile.max_partials) {
            Some(Reason::PartialLimit)
        } else if now.saturating_duration_since(self.last_full).as_secs()
            >= policy.full_after_secs.min(self.profile.max_full_age_secs)
        {
            Some(Reason::MaintenanceDue)
        } else if u64::from(aligned.width) * u64::from(aligned.height) * 100
            > u64::from(full.width)
                * u64::from(full.height)
                * u64::from(
                    policy
                        .max_partial_area_percent
                        .min(self.profile.max_partial_area_percent),
                )
        {
            Some(Reason::LargeArea)
        } else {
            None
        };
        Ok(Some(Plan {
            mode: if reason.is_some() {
                Mode::Full
            } else {
                Mode::Partial
            },
            reason: reason.unwrap_or(Reason::ChangedArea),
            region: if reason.is_some() { full } else { aligned },
            dirty,
            areas: new
                .components
                .iter()
                .filter(|c| changed_inside(previous, desired, c.rect, dirty_region))
                .map(|c| c.id.clone())
                .collect(),
        }))
    }

    pub fn complete(&mut self, operation: Operation, now: Instant) {
        if operation.plan.mode == Mode::Full {
            self.area_partials.clear();
            self.last_full = now;
        } else {
            for area in &operation.plan.areas {
                let count = self.area_partials.entry(area.clone()).or_default();
                *count = count.saturating_add(1);
            }
        }
        self.partials = self.area_partials.values().copied().max().unwrap_or(0);
        self.baseline_known = true;
        self.last_completed = Some(now);
        self.retry_at = None;
        self.failures = 0;
        self.active = None;
        self.completed = Some(operation);
    }

    pub fn failed(&mut self, now: Instant) {
        self.baseline_known = false;
        self.active = None;
        self.failures = self.failures.saturating_add(1);
        self.retry_at = Some(
            now + Duration::from_secs(1 << self.failures.saturating_sub(1).min(5))
                .max(Duration::from_millis(self.profile.min_retry_ms)),
        );
    }
}

pub(crate) fn changed_inside(previous: &Frame, desired: &Frame, rect: Rect, dirty: Rect) -> bool {
    if !rect.intersects(dirty) {
        return false;
    }
    let left = rect.x.max(dirty.x);
    let top = rect.y.max(dirty.y);
    let right = rect
        .right()
        .min(dirty.right())
        .min(u64::from(desired.width()));
    let bottom = rect
        .bottom()
        .min(dirty.bottom())
        .min(u64::from(desired.height()));
    (top..bottom as u32)
        .any(|y| (left..right as u32).any(|x| previous.is_black(x, y) != desired.is_black(x, y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperphase_core::SnapshotSet;
    use paperphase_render::Renderer;
    use serde_json::json;

    #[test]
    fn physical_health_deadline_refreshes_unchanged_pixels_and_resets_on_success() {
        let mut controller = Controller::new();
        controller.profile.scheduled_full = true;
        controller.profile.max_full_age_secs = 10;
        let now = Instant::now();
        controller.last_full = now;
        let layout = scene("Static information");
        let pixels = frame(&layout);
        let policy = RefreshPolicy::default();
        assert!(
            controller
                .plan(
                    &pixels,
                    &pixels,
                    &layout,
                    &layout,
                    &policy,
                    now + Duration::from_secs(9)
                )
                .unwrap()
                .is_none()
        );
        let plan = controller
            .plan(
                &pixels,
                &pixels,
                &layout,
                &layout,
                &policy,
                now + Duration::from_secs(10),
            )
            .unwrap()
            .unwrap();
        assert_eq!(plan.reason, Reason::MaintenanceDue);
        assert_eq!(plan.mode, Mode::Full);
        assert!(plan.dirty.is_none());
        controller.complete(
            Operation { revision: 0, plan },
            now + Duration::from_secs(11),
        );
        assert_eq!(
            controller.maintenance_deadline(&policy),
            Some(now + Duration::from_secs(21))
        );
        controller.profile.scheduled_full = false;
        assert!(
            controller
                .plan(
                    &pixels,
                    &pixels,
                    &layout,
                    &layout,
                    &policy,
                    now + Duration::from_secs(100)
                )
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn count_cleanup_is_due_without_more_changes_but_cannot_bypass_spacing() {
        let mut controller = Controller::new();
        controller.profile.scheduled_full = true;
        controller.profile.max_partials = 3;
        controller.profile.min_interval_ms = 180000;
        let now = Instant::now();
        controller.last_full = now;
        let layout = scene("No more incoming changes");
        let pixels = frame(&layout);
        let policy = RefreshPolicy {
            min_interval_ms: 3600000,
            ..RefreshPolicy::default()
        };
        for second in [1, 2, 3] {
            controller.complete(
                Operation {
                    revision: second,
                    plan: Plan {
                        mode: Mode::Partial,
                        reason: Reason::ChangedArea,
                        region: layout.components[0].rect,
                        dirty: None,
                        areas: vec![layout.components[0].id.clone()],
                    },
                },
                now + Duration::from_secs(second),
            );
        }
        let due = now + Duration::from_secs(3);
        let plan = controller
            .plan(&pixels, &pixels, &layout, &layout, &policy, due)
            .unwrap()
            .unwrap();
        assert_eq!(plan.reason, Reason::PartialLimit);
        assert_eq!(plan.mode, Mode::Full);
        // Full spacing runs from the previous full refresh.
        assert_eq!(
            controller.ready_at(&policy, due, Mode::Full),
            now + Duration::from_secs(180)
        );
        controller.failed(due);
        assert_eq!(
            controller.ready_at(&policy, due, Mode::Full),
            now + Duration::from_secs(180)
        );
    }

    fn two_areas() -> Layout {
        let mut layout = scene("A");
        let mut second = layout.components[0].clone();
        second.id = "b".into();
        second.rect.x = 136;
        second.rect.width = 112;
        layout.components.push(second);
        layout
    }

    fn set_text(layout: &mut Layout, index: usize, text: &str) {
        layout.components[index].blocks[0].source =
            paperphase_core::TextSource::Literal { text: text.into() };
    }

    #[test]
    fn partial_counts_are_per_area_and_one_full_area_forces_a_full_refresh() {
        let mut controller = Controller::new();
        controller.profile.scheduled_full = true;
        controller.profile.max_partial_area_percent = 100;
        controller.profile.max_full_age_secs = 3600;
        let policy = RefreshPolicy {
            full_after_partials: 3,
            max_partial_area_percent: 100,
            ..RefreshPolicy::default()
        };
        let now = Instant::now();
        controller.last_full = now;
        let mut shown = two_areas();
        let mut pixels = frame(&shown);
        // Area "a" changes three times; area "b" once.
        for (step, (index, text)) in [(0, "A1"), (1, "B1"), (0, "A2"), (0, "A3")]
            .into_iter()
            .enumerate()
        {
            let mut next = shown.clone();
            set_text(&mut next, index, text);
            let desired = frame(&next);
            let at = now + Duration::from_secs(step as u64 + 1);
            let plan = controller
                .plan(&pixels, &desired, &shown, &next, &policy, at)
                .unwrap()
                .unwrap();
            assert_eq!(plan.mode, Mode::Partial, "step {step}");
            assert_eq!(plan.areas, vec![next.components[index].id.clone()]);
            controller.complete(Operation { plan, revision: 1 }, at);
            shown = next;
            pixels = desired;
        }
        assert_eq!(controller.area_partials["a"], 3);
        assert_eq!(controller.area_partials["b"], 1);
        assert_eq!(controller.partials, 3);
        // Area "a" reached the limit, so even a change to "b" becomes full.
        let mut next = shown.clone();
        set_text(&mut next, 1, "B2");
        let at = now + Duration::from_secs(10);
        let plan = controller
            .plan(&pixels, &frame(&next), &shown, &next, &policy, at)
            .unwrap()
            .unwrap();
        assert_eq!((plan.mode, plan.reason), (Mode::Full, Reason::PartialLimit));
        controller.complete(Operation { plan, revision: 2 }, at);
        assert!(controller.area_partials.is_empty());
        assert_eq!(controller.partials, 0);
    }

    #[test]
    fn partials_follow_the_short_spacing_and_full_refreshes_the_long_one() {
        let mut controller = Controller::new();
        controller.profile.min_interval_ms = 180_000;
        controller.profile.min_partial_interval_ms = 10_000;
        let policy = RefreshPolicy {
            min_interval_ms: 0,
            ..RefreshPolicy::default()
        };
        let now = Instant::now();
        // Startup has no previous operation and does not wait.
        assert_eq!(controller.ready_at(&policy, now, Mode::Full), now);
        controller.last_full = now;
        controller.last_completed = Some(now + Duration::from_secs(60));
        assert_eq!(
            controller.ready_at(&policy, now, Mode::Partial),
            now + Duration::from_secs(70)
        );
        assert_eq!(
            controller.ready_at(&policy, now, Mode::Full),
            now + Duration::from_secs(180)
        );
        // A full-only profile spaces every operation by the full interval.
        controller.profile.partial = false;
        assert_eq!(
            controller.ready_at(&policy, now, Mode::Partial),
            now + Duration::from_secs(240)
        );
    }

    #[test]
    fn unchanged_full_preference_between_changed_components_does_not_force_full() {
        let mut old = scene("A");
        old.components[0].rect = Rect {
            x: 0,
            y: 0,
            width: 64,
            height: 64,
        };
        for (id, x, text, hint) in [
            ("middle", 80, "Keep", RefreshHint::Full),
            ("right", 160, "C", RefreshHint::Partial),
        ] {
            let mut component = old.components[0].clone();
            component.id = id.into();
            component.rect.x = x;
            component.refresh_hint = hint;
            component.blocks[0].source = paperphase_core::TextSource::Literal { text: text.into() };
            old.components.push(component);
        }
        let mut new = old.clone();
        new.components[0].blocks[0].source =
            paperphase_core::TextSource::Literal { text: "B".into() };
        new.components[2].blocks[0].source =
            paperphase_core::TextSource::Literal { text: "D".into() };
        let mut controller = Controller::new();
        controller.profile.max_partial_area_percent = 100;
        let policy = RefreshPolicy {
            max_partial_area_percent: 100,
            ..RefreshPolicy::default()
        };
        let before = frame(&old);
        let after = frame(&new);
        assert_eq!(
            controller
                .plan(&before, &after, &old, &new, &policy, Instant::now())
                .unwrap()
                .unwrap()
                .mode,
            Mode::Partial
        );
        new.components[0].refresh_hint = RefreshHint::Full;
        assert_eq!(
            controller
                .plan(&before, &after, &old, &new, &policy, Instant::now())
                .unwrap()
                .unwrap()
                .reason,
            Reason::ComponentRequest
        );
    }

    #[test]
    fn switching_display_inversion_always_requests_a_full_refresh() {
        let old = scene("Same");
        let mut new = old.clone();
        new.inverted = true;
        let mut controller = Controller::new();
        controller.profile.max_partial_area_percent = 100;
        let policy = RefreshPolicy {
            max_partial_area_percent: 100,
            ..RefreshPolicy::default()
        };
        let (before, after) = (frame(&old), frame(&new));
        let plan = controller
            .plan(&before, &after, &old, &new, &policy, Instant::now())
            .unwrap()
            .unwrap();
        assert_eq!(
            (plan.mode, plan.reason),
            (Mode::Full, Reason::DisplayInverted)
        );
        let mut edited = new.clone();
        edited.components[0].blocks[0].source = paperphase_core::TextSource::Literal {
            text: "Next".into(),
        };
        assert_eq!(
            controller
                .plan(
                    &after,
                    &frame(&edited),
                    &new,
                    &edited,
                    &policy,
                    Instant::now()
                )
                .unwrap()
                .unwrap()
                .mode,
            Mode::Partial
        );
    }

    fn scene(text: &str) -> Layout {
        serde_json::from_value(
            json!({"schema_version":1,"display":{"id":"test","width":256,"height":128},
            "components":[{"id":"a","rect":{"x":3,"y":3,"width":128,"height":64},"padding":0,
                "blocks":[{"id":"text","font_size":20,"source":{"kind":"literal","text":text}}]}]}),
        )
        .unwrap()
    }
    fn frame(layout: &Layout) -> Frame {
        Renderer::new()
            .unwrap()
            .render(
                layout,
                &SnapshotSet {
                    schema_version: 1,
                    snapshots: vec![],
                },
                100,
            )
            .unwrap()
            .frame
    }
    #[test]
    fn changed_pixels_are_aligned_outwards_and_unchanged_frames_need_no_operation() {
        let controller = Controller::new();
        let old = scene("A");
        let new = scene("B");
        let before = frame(&old);
        let after = frame(&new);
        assert!(
            controller
                .plan(
                    &before,
                    &before,
                    &old,
                    &old,
                    &RefreshPolicy::default(),
                    Instant::now()
                )
                .unwrap()
                .is_none()
        );
        let plan = controller
            .plan(
                &before,
                &after,
                &old,
                &new,
                &RefreshPolicy::default(),
                Instant::now(),
            )
            .unwrap()
            .unwrap();
        assert_eq!(plan.mode, Mode::Partial);
        assert_eq!(plan.region.x % 8, 0);
        assert_eq!(plan.region.width % 8, 0);
        let dirty = plan.dirty.unwrap();
        assert!(plan.region.x <= dirty.x && plan.region.right() >= dirty.right());
        assert!(plan.region.y <= dirty.y && plan.region.bottom() >= dirty.bottom());
        assert!(plan.region.right() <= 256 && plan.region.bottom() <= 128);
        let mut edge = scene("");
        edge.display.width = 255;
        edge.display.height = 127;
        edge.components[0].rect = Rect {
            x: 223,
            y: 95,
            width: 32,
            height: 32,
        };
        edge.components[0].border = true;
        let mut blank = edge.clone();
        blank.components.clear();
        let plan = controller
            .plan(
                &frame(&blank),
                &frame(&edge),
                &blank,
                &edge,
                &RefreshPolicy::default(),
                Instant::now(),
            )
            .unwrap()
            .unwrap();
        assert_eq!(plan.mode, Mode::Partial);
        assert_eq!(plan.region.right(), 255);
        assert_eq!(plan.region.bottom(), 127);
    }
    #[test]
    fn moved_and_removed_content_invalidates_the_old_pixels() {
        let controller = Controller::new();
        let old = scene("A");
        let mut new = old.clone();
        new.components[0].rect.x = 128;
        let plan = controller
            .plan(
                &frame(&old),
                &frame(&new),
                &old,
                &new,
                &RefreshPolicy::default(),
                Instant::now(),
            )
            .unwrap()
            .unwrap();
        assert!(plan.region.x < 32 && plan.region.right() > 128);
        new.components.clear();
        let removed = controller
            .plan(
                &frame(&old),
                &frame(&new),
                &old,
                &new,
                &RefreshPolicy::default(),
                Instant::now(),
            )
            .unwrap()
            .unwrap();
        assert!(removed.dirty.is_some());
    }
    #[test]
    fn host_rules_override_partial_requests_and_full_requests_are_honoured() {
        let mut controller = Controller::new();
        let old = scene("A");
        let mut new = scene("B");
        new.components[0].refresh_hint = RefreshHint::Partial;
        let before = frame(&old);
        let after = frame(&new);
        let policy = RefreshPolicy::default();
        let mut previously_full = old.clone();
        previously_full.components[0].refresh_hint = RefreshHint::Full;
        assert_eq!(
            controller
                .plan(
                    &before,
                    &after,
                    &previously_full,
                    &new,
                    &policy,
                    Instant::now()
                )
                .unwrap()
                .unwrap()
                .mode,
            Mode::Partial
        );
        controller.profile.partial = false;
        assert_eq!(
            controller
                .plan(&before, &after, &old, &new, &policy, Instant::now())
                .unwrap()
                .unwrap()
                .reason,
            Reason::PartialUnsupported
        );
        controller.profile.partial = true;
        controller.baseline_known = false;
        let recovery = controller
            .plan(&before, &before, &old, &old, &policy, Instant::now())
            .unwrap()
            .unwrap();
        assert_eq!(recovery.reason, Reason::UnknownBaseline);
        assert_eq!(recovery.region.width, 256);
        controller.baseline_known = true;
        new.components[0].refresh_hint = RefreshHint::Full;
        assert_eq!(
            controller
                .plan(&before, &after, &old, &new, &policy, Instant::now())
                .unwrap()
                .unwrap()
                .reason,
            Reason::ComponentRequest
        );
    }
    #[test]
    fn count_age_area_and_profile_caps_promote_partial_updates() {
        let mut controller = Controller::new();
        let old = scene("A");
        let new = scene("B");
        let before = frame(&old);
        let after = frame(&new);
        let now = Instant::now();
        let mut policy = RefreshPolicy {
            full_after_partials: 2,
            ..RefreshPolicy::default()
        };
        for count in 0..=2 {
            let plan = controller
                .plan(&before, &after, &old, &new, &policy, now)
                .unwrap()
                .unwrap();
            assert_eq!(
                plan.mode,
                if count == 2 {
                    Mode::Full
                } else {
                    Mode::Partial
                }
            );
            controller.complete(
                Operation {
                    plan,
                    revision: count as u64,
                },
                now,
            );
        }
        assert_eq!(controller.partials, 0);
        policy.full_after_secs = 1;
        assert_eq!(
            controller
                .plan(
                    &before,
                    &after,
                    &old,
                    &new,
                    &policy,
                    now + Duration::from_secs(2)
                )
                .unwrap()
                .unwrap()
                .reason,
            Reason::MaintenanceDue
        );
        policy.full_after_secs = 604800;
        policy.full_after_partials = 1000;
        controller.partials = controller.profile.max_partials;
        assert_eq!(
            controller
                .plan(&before, &after, &old, &new, &policy, now)
                .unwrap()
                .unwrap()
                .reason,
            Reason::PartialLimit
        );
        controller.partials = 0;
        policy.max_partial_area_percent = 1;
        let wide = scene("A larger area");
        assert_eq!(
            controller
                .plan(&before, &frame(&wide), &old, &wide, &policy, now)
                .unwrap()
                .unwrap()
                .reason,
            Reason::LargeArea
        );
        policy.max_partial_area_percent = 100;
        controller.profile.max_partial_area_percent = 1;
        assert_eq!(
            controller
                .plan(&before, &frame(&wide), &old, &wide, &policy, now)
                .unwrap()
                .unwrap()
                .reason,
            Reason::LargeArea
        );
    }
    #[test]
    fn spacing_and_failure_backoff_use_monotonic_time_and_success_resets_failures() {
        let mut controller = Controller::new();
        let now = Instant::now();
        let policy = RefreshPolicy {
            min_interval_ms: 0,
            ..RefreshPolicy::default()
        };
        controller.last_completed = Some(now);
        assert_eq!(
            controller.ready_at(&policy, now, Mode::Partial),
            now + Duration::from_millis(250)
        );
        for failure in 0..8 {
            controller.failed(now);
            assert!(!controller.baseline_known);
            assert_eq!(
                controller.ready_at(&policy, now, Mode::Full),
                now + Duration::from_secs(1 << failure.min(5))
            );
        }
        let scene = scene("A");
        let plan = controller
            .plan(&frame(&scene), &frame(&scene), &scene, &scene, &policy, now)
            .unwrap()
            .unwrap();
        controller.complete(Operation { plan, revision: 1 }, now);
        assert!(controller.baseline_known);
        assert_eq!(controller.failures, 0);
        assert!(controller.retry_at.is_none());
    }
}
