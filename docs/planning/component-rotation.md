# Alternating components and making better use of display space

Owners can rotate components with **Show in turns**. Foundation.4 introduced heavier default text and **Update all**.
The following list tracks the subsequent display work.

1. Combined RSS headlines are implemented. Combine selected feeds into a short list. Keep the source
   visible beside each headline and reuse the feeds' existing polling schedules.
2. Whole-display pages and time-of-day scheduling are implemented together.
   Give pages an order and dwell time. Pin components such as a clock across
   pages. At each change, rotate among pages eligible at the current local time.
   An always-eligible page can fill gaps between scheduled views.

The page editor should make its timezone visible and preview a page without
refreshing the panel. Exercise window boundaries, ranges that cross midnight,
clock changes and quiet-hours resume. Confirm readability and cadence on the Pi.

Separately, prioritising imminent events and alternating summaries with detail
remain potential improvements.

## Requested capability: show components in turns

Let an owner select a component and choose **Show in turns**, then add compatible
existing or saved designs to the same display area. Show a simple ordered list,
a **Timing & pause** disclosure, and previous/next preview controls in the browser.
The display is not assumed to have touch controls. A first version should keep
one fixed outer rectangle and fit every member inside it. It must not silently
shrink text, crop a design or move neighbouring components.

Model this as one display-area owner containing multiple alternate component
presentations. Its outer rectangle obeys the existing no-overlap rule against
other components. Internal items retain the newly approved overlap behavior.
Only the active presentation renders. Hide inactive content entirely. Keep
source/attribution visible where required. An optional position cue such as
“2 of 4” can explain that more information is available without taking much room.

Prefer a slow, hardware-appropriate default (five minutes is the owner-confirmed default, not a
vendor-prescribed panel setting). Keep time-critical information pinned while lower
urgency news rotates. Allow pausing/turning off rotation and previewing every
member without waiting for physical refreshes. Advanced scheduling can be added
later rather than leading the first-use workflow.

## Reliability and acceptance

- Rotate cached snapshots. Do not tie provider fetches to presentation changes.
- Share the normal host renderer, serial refresh controller, quiet hours, rate
  limits, maintenance/full-refresh rules and retry/backoff behavior.
- Coalesce eligible changes where possible. Do not race independent timers or
  replay a backlog of missed transitions after sleep/restart.
- Give a successfully shown component its readable dwell time. Keep the last
  completed image if a replacement frame or panel operation fails. Treat an
  unchanged frame as a logical transition without unnecessary panel activity.
- Distinguish a successful empty source from unavailable data. An optional
  skip-empty policy must leave a meaningful fallback if every member is empty.
  Stale last-good information must remain labelled rather than disappearing
  silently. Reuse existing data-status/privacy behavior.
- Retain named designs and connection bindings. Deleting a design/connection
  must not silently switch a group to unrelated content. Define usable recovery
  for missing members and incompatible dimensions.
- Test manual preview, reorder/remove, persistence/restart, all-empty/unavailable
  members, varying data lengths, source errors, busy/failed refreshes, clock
  changes, quiet-hours resume and physical readability/ghosting.

## Details for the deferred improvement backlog

The descriptions below give examples for the agreed sequence above and the
remaining ideas.

1. **Combined source lists:** merge selected feeds into one headline list, retain
   source labels, and show only the useful top few entries. Complements alternate
   custom designs when owners prefer one consistent news layout.
2. **Display pages with pinned information:** rotate broader views such as
   Calendar, Travel and News, while keeping a small clock/next-event area fixed.
3. **Scheduled views:** show travel information on weekday mornings and a
   different view in the evening, with clear timezone and manual override.
4. **Relevant information first:** show upcoming events/departures and meaningful
   changes such as imminent rain rather than distant or unchanged detail. Keep
   ranking/eligibility understandable and critical information visible.
5. **Summary and detail:** compact “next / later / count” summaries, with slower
   detail pages for longer headlines or agendas. Preserve the owner-approved
   readable text floor rather than automatically squeezing fonts smaller.

Suggested starting combination: pinned important information, one rotating news
area, and combined feeds where a shared template is sufficient. Evaluate the
physical refresh results before adding several independent rotation areas or
whole-screen cycling. Avoid scrolling text/animations on this display.

## Proposed first priority rule

Start with an optional rule on a Google Calendar member of a **Show in turns**
area. The owner chooses a lead time. For a 09:00 event with a 15-minute lead,
the host can determine eligibility at 08:45 from the latest usable snapshot.
Evaluate the rule again when choosing the next item. Skip stale data, cancelled
and all-day events, and events whose start time has passed.

Finish the current item's dwell, then give a qualifying calendar member the
next turn. Resolve simultaneous matches in editor order. Remember the event
occurrence once the chosen item is acknowledged on the display, so the same
meeting cannot claim each turn. Page schedules, manual pause, quiet hours and
the physical refresh policy still govern display changes. Show a reason and a
simulated time in the draft preview. Verify lead-time boundaries, simultaneous
matches, cancellation and refresh failure before extending the rule to
transport or weather. This is a proposal awaiting owner feedback.

## Confirmed first implementation

- Move an existing component into the rotating area, freeing its former space.
  Keep this change in the layout draft with Undo/Discard until Save to display.
- Let the owner set time per item, with a five-minute default. Start an item's
  dwell only when it is successfully shown. Hardware/quiet-hours limits may
  delay a switch. Content refreshes and full maintenance of the same item do
  not restart its dwell. Preview Previous/Next affects the editor only.
- One stable outer rectangle owns non-overlapping display space. Members keep
  their sizes, content, fonts and bindings. Fit/resize failures retain the draft
  and explain the needed room. No silent text scaling or neighbour movement.
- Use independent embedded copies of members/designs, matching placed component
  behaviour. Keep rotation separate from provider polling and library lifetime.

## Direction contract

THESIS: one calm area can carry several useful views while important neighbours
stay pinned. Rotation is a property of a display area, not a new screen mode.

OWN-WORLD: inherit DESIGN.md's paper surfaces, green selection, native controls
and Content/Position/Style inspector. No new visual identity or component family.

STORY: select Show in turns, add existing components or saved designs, check each
item with Previous/Next, set its readable dwell and explicitly save the layout.

FIRST VIEWPORT: retain the main canvas and task bar. The selected area's Content
inspector shows the ordered item list, preview navigation and Add item action.
Position edits the shared area and Style retains the shared refresh preference.

FORM: extend the existing canvas/inspector surface. No whole-surface or visual-world
roll is needed. Use the existing task picker for member selection.

FINISH: unreviewed and undocumented is unfinished. This build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.
