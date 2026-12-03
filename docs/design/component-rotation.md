# Components shown in turns

![Rotation editor with synthetic sample headlines](images/component-rotation.png)

A top-level `Component` can contain one `Rotation`. A rotation stores an ordered list of one to eight independent component copies.
It also stores `interval_secs` (5–86400 seconds), `paused` and an optional `paused_member`.
The editor starts at five minutes per item.

Each item starts at local coordinates `(0,0)` and keeps its dimensions, blocks, bindings, typography and refresh preference.
An item cannot contain another rotation. Smaller items leave blank space to the right or below.
The entire outer rectangle stays reserved, including its blank space. Other top-level components cannot overlap it.

Validation checks every inactive member and counts all stored text against the
existing layout budget. Layouts permit at most 128 presentations in total.
Library designs are copied into the layout. Deleting the library record does
not remove a placed item. Whole rotating areas cannot be saved as reusable
individual designs or sent to the component fit operation.

`Layout::resolve_rotations` validates the declaration and replaces each area
with its selected flat component, retaining the area's identity and position.
The normal renderer therefore retains all clock, icon, stale/missing-data,
privacy, overflow and attribution behavior. It never draws inactive members.
The stronger of the area's and member's refresh preferences applies (Full,
then Partial, then Automatic). Only visible members contribute clock/freshness
render deadlines. Provider polling remains independent.

The server keeps an in-memory presentation record per area: acknowledged member,
monotonic start instant and pause state. It predicts at most one next item. A
successful driver acknowledgement starts that item's dwell. An identical-pixel
transition can acknowledge logically without operating the panel. Data changes
and maintenance refreshes of the same item do not reset dwell. Pausing retains
a selected item. Resuming gives it a full new dwell. Restart begins at the first
or configured paused item without replaying missed turns. A physical startup
makes no shown-item claim until its recovery full refresh succeeds.

```mermaid
flowchart LR
  D[Saved area and item order] --> S[Acknowledged dwell expires]
  S --> R[Resolve next item with cached data]
  R --> C[Shared refresh controller]
  C -->|quiet hours or spacing| W[Wait and coalesce]
  W --> R
  C -->|successful output| A[Acknowledge item and start dwell]
  C -->|failure| F[Keep completed image and retry full]
  F --> C
  A --> S
```

All areas use the existing serialized output worker, quiet hours, retry gates,
partial-area limits, shared partial count and timed full cleanup. A failed
switch retains the prior completed image and timer record until recovery.
Missed dwell periods advance once on resume, rather than replaying a backlog.
No skip-empty policy is introduced: unavailable and empty content use the
renderer’s existing visible status/fallback behavior.

`GET /api/state` reports rotation epoch and, for each area, shown and candidate
member IDs, pause state and estimated next dwell deadline. The estimate is not
a promise to bypass panel limits. `POST /api/preview` accepts either the existing
layout body or `{layout, rotation_selection: {area_id: member_id}}`. Preview
selection is validated, never persisted and never sent to the display.

The existing Content inspector contains Show in turns, timing/pause disclosure,
ordered members, Previous/Next, Add item, and edit/reorder/remove actions.
Position edits the shared rectangle. Style edits its refresh preference/name.
The shared picker moves existing components or copies saved designs, or opens
the existing component designer for a new member. Incompatible designs require
an explicit area enlargement with free space or editing to fit. Draft history,
Undo, Discard and Save work across these operations. Keyboard dismissal returns
to the invoking Add item control. Preview navigation stays outside draft history
and cannot make the layout dirty.

Desktop simulator and automated tests are distinct from physical screen checks.
The CLI static simulator renders the first item or the selected paused item. The `serve` command
provides timed rotation. See [owner instructions](../usage/component-rotation.md).

## Validation

`sh scripts/check.sh` passed 203 Rust tests and 11 Python adapter tests. The
39 existing browser flows and six rotation flows passed.
They covered creation, member design and preference edits, source-preserving moves and independent library copies.
They also checked preview isolation, pause, order, removal, focus restoration and recovery after sizing errors. Desktop tests include failed switches, identical-pixel transitions,
quiet-hours resume, renderer boundaries and saved-definition restart. The ARM64
release build also passed.

A fresh Impeccable reviewer checked the rendered desktop/mobile states. Its
four requested changes—first-viewport Add item/list visibility, explicit preview
wording, picker focus/expanded state and documentation—were scored resolved.
The stable timing disclosure and per-member Style preference passed narrow
follow-up review. The established design system was preserved.

On the owner's 800×480 monochrome V2/Rev2.3 hardware, an isolated workspace ran
A → B → A at the configured 300-second dwell. The startup full refresh measured
5.744 s. Subsequent partial waveforms measured 0.422 s and 0.417 s. Successful
presentation acknowledgements were about 305 s apart, including render/worker
and transfer overhead. Both partial operations used a 240×72 region. Output
pixel comparison confined every change to the rotating area, and the final A
frame matched the first exactly. The owner confirmed both the initial readable
layout and clean A → B → A with the pinned area unchanged.

The test did not modify the live layout: its hash remained identical. The
regular service was restarted with the tested build and inherited cooldown.
Its recovery full refresh acknowledged saved revision 5, returning to idle
without an error. The normal layout is restored. These results
qualify this cycle on the attached panel. Longer-duration ghosting qualification
and real provider/account longevity remain separate foundation work.

## Whole-display pages and local time windows

A layout may carry an ordered `pages` array. Each page has an ID, a name,
a dwell duration, a list of component IDs, and an optional daily time window.
Unassigned components are pinned. A component belongs to at most one page.
Different pages may use the same rectangle. Each page still reserves the space
occupied by pinned components. Older layouts open with every component visible.

The scheduler converts the current instant to the window's IANA timezone.
The window includes its start and excludes its end. A start later than its end spans
midnight. During a repeated hour, both occurrences use the same local eligibility
rule. A spring-forward gap has no instants to evaluate.

At the end of the displayed page's dwell, the scheduler walks forward through
the ordered list to the next eligible page. If a window closes earlier, the page
loses eligibility immediately. With no eligible pages it renders pinned content
alone. A display acknowledgement starts the next page's dwell. An unchanged
frame also counts as an acknowledgement. Provider polling, display cooldowns,
quiet hours and retries use their existing paths. A widget's own rotation begins
again when its page returns. The browser can preview any page including one
currently outside its window.
