# Area partial refresh, component update intervals and clocks

Status: agreed with the owner on 2026-12-04 and implemented. See the
[design notes](../design/area-partial-refresh.md). Physical qualification of the
new limits is pending.

Time-sensitive components, such as the Luas board or a clock, should update their
own area of the screen soon after their data changes. The rest of the display keeps
its slower cadence. The physical panel must still get regular full refreshes to
clear ghosting.

## Current behaviour

The partial profile `waveshare-7.5-v2-partial` allows one operation every 180
seconds, three partial updates before a full refresh, a 40% partial area and a
30-minute maximum age. The partial count is for the whole screen. These are
Paperphase's conservative qualification values, not vendor limits. Waveshare
advises a full refresh after several partials, sleep between operations and
regular full refreshes. It does not publish a number for this panel.

## Decisions

1. **Partial counts per area.** The controller keeps a partial count for each
   component. A partial update adds one to every component whose pixels changed.
   When any component reaches the limit, the next update is a full refresh, and a
   full refresh resets every count. The limit is the existing Device setting
   **Full refresh after partial updates**, now per area, with a default of 10. The
   profile cap rises from 3 to 10. The 30-minute maximum age and the 40% partial
   area limit stay.
2. **Partial spacing.** Partial updates can start 10 seconds after the previous
   operation. Full refreshes keep 180 seconds after the previous full refresh,
   and also wait 10 seconds after any operation. The driver journal keeps its
   format. Restart recovery still waits 180 seconds after the last operation.
3. **Component update interval.** Each component has an optional **Minimum time
   between updates**, from 10 to 86,400 seconds, set in the Style tab. A component
   updates when its pixels change, at most once per interval. On the partial
   profile, components without a setting use 180 seconds, the current cadence.
   The simulator keeps updating immediately.
4. **Update on change only.** Unchanged pixels already skip hardware work. With
   an interval of 10 seconds, a component effectively updates whenever its data
   changes.
5. **Clocks.** Add **Digital clock** and **Analog clock** to the add-component
   picker. The digital clock uses the existing time text. The analog clock is a
   new built-in block kind, `analog_clock`, drawn by the renderer: a round face
   with hour marks, hour and minute hands, and optional 12, 3, 6 and 9 numerals.
   Both templates set a 60-second update interval, so they update every minute.

   Clocks are built in, not Wasm plugins. A plugin fetches data over the network
   on a schedule and cannot draw. A clock must render at the moment the screen
   updates.

## Holding back components that are not due

The renderer produces one desired frame for the whole layout. Before planning
a partial update, the scheduler compares the desired frame with the displayed
frame, component by component:

- A component whose pixels changed is **due** when its interval has passed
  since its pixels were last sent to the panel.
- Pixels outside every component, layout saves, rotating areas and update
  maintenance frames are always due.
- If every changed component is due, the whole desired frame is sent.
- If none is due, the scheduler waits until the earliest one becomes due.
- Otherwise the scheduler sends a composed frame: the desired frame with each
  held component's rectangle copied back from the displayed frame. Components
  never overlap, so this is a rectangle copy. The desired frame stays queued for
  the held components.

A full refresh always sends the whole desired frame and marks every component as
sent. The displayed-text description can briefly describe a held component's new
text before its pixels appear.

```mermaid
flowchart TD
    D[Desired frame] --> C{Changed components due?}
    C -->|All| W[Send desired frame]
    C -->|None| S[Wait for the earliest due time]
    C -->|Some| M[Compose: copy held rectangles from the displayed frame]
    M --> P[Partial update of due components]
    P --> Q[Keep the desired frame queued]
```

## Verification

- Controller: per-area counts, the full refresh when one area reaches the
  limit, reset after a full refresh, 10-second partial spacing, 180-second full
  spacing and startup without waiting.
- Driver: partial operations 10 seconds apart are accepted on the partial profile,
  and restart recovery keeps 180 seconds.
- Scheduler: a fast component updates while a slow neighbour's change is held,
  and the held change appears when due.
- Renderer: the analog clock draws hands at the right angles, stays inside its
  block and is described as text.
- Editor: the interval field saves, and both clocks can be added.
- Physical, by the owner: watch the Luas card through several full refresh cycles
  and overnight for ghosting that a full refresh does not clear. If it appears,
  lower the per-area limit or raise the spacing. Keep this separate from desktop
  validation.
