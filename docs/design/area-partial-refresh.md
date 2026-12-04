# Area partial refresh, update intervals and clocks

Time-sensitive components update their own area of the panel soon after their
content changes. The rest of the display keeps its slower cadence. The agreed plan
is in [planning](../planning/area-partial-refresh.md).

## Partial counts per area

`Controller` keeps `area_partials`, a count for each component ID. `plan` records
in `Plan.areas` the components whose pixels the operation changes, using the
existing per-component pixel comparison. `complete` adds one to each of those
counts, and a full refresh clears them. `partials` is the highest count, so the
existing **Full refresh after partial updates** policy and the `partial_count`
status field now mean "in any one area".

| Profile value | Full only | Partial (`waveshare-7.5-v2-partial`) | Simulator |
| --- | ---: | ---: | ---: |
| `min_interval_ms`, full spacing | 180,000 | 180,000 from the previous full | 250 |
| `min_partial_interval_ms` | — | 10,000 after any operation | 250 |
| `default_update_secs` per component | — | 180 | 0 |
| `max_partials` per area | 0 | 10 | 20 |

`ready_at` takes the planned mode. A partial waits for the short spacing. A full
refresh on a partial-capable profile waits for both the short spacing and 180
seconds since the previous full refresh. Startup does not wait in the controller.
The driver journal keeps its format: ordinary partial work needs 10 seconds after
the last completed operation, and restart recovery keeps 180 seconds.

## Component update intervals

`Component.min_update_secs` is optional, 10–86,400 seconds, and not allowed on a
rotating area (its items set their own). The workspace records when each
component's pixels were last sent (`component_sent`) and which rotating items are
shown (`shown_selection`).

Before planning, `hold_back` compares the desired frame with the displayed frame:

1. Layout saves, update maintenance, recovery, owner refresh requests and due
   cleanup send the whole desired frame.
2. A changed component is due when its interval has passed since its pixels were
   sent, or when its rotating item changed.
3. If every changed component is due, the desired frame is sent. If none is,
   the worker sleeps until the earliest due time or the next change.
4. Otherwise the held components' rectangles are copied back from the displayed
   frame (`Frame::copy_rect_from`). The composed frame is sent and the desired
   frame stays queued. If the plan for the composed frame is a full refresh, the
   whole desired frame is sent instead.

Unchanged pixels never start an operation, so a 10-second interval means "update
whenever the content changes". The displayed-text description can describe a held
component's newer text before its pixels appear.

## Clocks

![Analog faces with and without numerals, an inverted face, and two digital clocks](images/clock-components.png)

This 800 × 480 frame comes from the Rust renderer at 09:29 Dublin time.

The editor's **Digital clock** template uses the existing time text at 72 pixels
with a long date below. **Analog clock** uses the new `analog_clock` block kind
with a timezone and optional numerals. Both templates set a 60-second interval and
prefer partial updates. The scheduler wakes at each local minute boundary for
either kind.

The renderer draws the face in the largest square that fits the block, aligned by
the block's alignment. Every pixel whose centre lies within half the stroke width
of a segment is inked, which gives even 1-bit strokes at any angle. The rim width
is 1/40 of the diameter, at least 2 pixels. Hour marks are longer at 12, 3, 6 and
9, where numerals replace them when enabled. The hour hand advances with the
minutes. With numerals the hands are shorter, so they never cross the numerals.
The readable description is the local time, such as `09:29`.

Clocks are built in, not Wasm plugins, because a plugin fetches data on a schedule
and cannot draw at render time.

## Verification

- `display.rs`: per-area counts, a full refresh when one area reaches the limit,
  reset after a full refresh, partial and full spacing, and startup without waiting.
- `driver.rs`: the partial profile values, and journal spacing of 10 seconds for
  partial work and 180 seconds for restart recovery.
- `scheduling.rs`: a due component updates while a neighbour keeps its displayed
  pixels, waiting, and whole-frame sends for saves and refresh requests.
- `rendering.rs`: analog hands at 03:00 and 09:30, nothing outside the block, and
  the text description.
- `editor.spec.ts`: both clocks can be added, and the interval saves.

Ghosting from 10 partials per area at 10-second spacing has not been checked on the
physical panel.
