# Inverted components

Status: implemented. See the [design notes](../design/inverted-components.md).

Plan for white-on-black components. Owners use inversion to give one part of
the display more weight than the rest, such as a header bar or the next
departure.

## Decision

Inversion is mainly a property of each component. A display-wide flag was
added after that, as a second stage. It is described at the end of this plan.

Per-component inversion gives the layout a visual hierarchy. Whole-screen
inversion only changes the appearance. Large solid black areas also ghost more
and take more refresh power on most e-paper panels. A few inverted components
keep that cost in a small area. Whole-screen inversion would make every frame
mostly black.

## Data model

`Component` gets `inverted: bool`. Serde fills a missing value with `false`, and
serialization leaves out `false`, so layouts saved before this change load and
save without a difference.

A rotating area must not be inverted. Its members already have their own
appearance, the same rule that applies to `border`. Each member can set its own
`inverted` value. Layout validation rejects `inverted: true` on a rotating area.

## Rendering

The renderer draws the component as usual. It then flips every pixel inside the
component rectangle, with XOR on the packed frame:

1. If `inverted` is set, clear the component rectangle to white.
2. Draw the border, text, icons, QR codes and the status band.
3. If `inverted` is set, flip all bits in the component rectangle.

Step 1 makes the result independent of earlier drawing. Components on the
rendered page do not overlap, so this does not change other components.

The flip covers the padding, border and the `STALE DATA` or `NO DATA` band. The
band therefore stays readable. Text layout, measurement, clipping and the glyph
cache do not change. The flip runs a whole byte at a time inside the rectangle
and handles the partial edge bytes with a mask.

Frame comparison stays as it is. When a component changes from normal to
inverted, every pixel in its rectangle changes. The difference bounds then
contain that rectangle, and the refresh controller handles it like any other
change.

### QR codes

Some scanners do not read light-on-dark QR codes. The editor shows a note when a
component that contains a QR code is inverted. The renderer does not change the
QR modules.

## Editor

The Style tab gets an **Invert colours** checkbox next to **Draw component
border**. The checkbox is in the main component inspector and in the design
session that edits rotating-area members. The preview uses the server render,
so it shows the result with no client-side drawing.

## Whole-display inversion

`Layout.inverted` uses the same serde rules as the component flag. The renderer
flips the whole frame after it draws all components. Component inversion is
therefore relative to the display: an inverted component on an inverted display
shows black on white and stays in contrast.

When `inverted` differs between the old and new layout, the refresh controller
chooses a full refresh with the reason `display_inverted`. It does this before
it checks component hints, partial limits and changed area. Every pixel
changes, so a partial update would gain nothing and would leave the most
ghosting. Physical-display rules (unknown baseline, maintenance, no partial
support) still come first.

The editor shows the checkbox in the **Display & pages** panel above the canvas.

## Verification

- Model: old layouts load with `inverted = false`, and `false` is not written
  on save. An inverted rotating area fails validation.
- Renderer: each pixel of an inverted component is the flip of the same
  component rendered normally. Pixels outside the rectangle do not change. Test
  widths that are not a multiple of eight, and a stale component.
- Frame difference: changing only `inverted` reports the component rectangle.
- Editor: a browser test turns on the checkbox, saves, and checks the saved
  layout and the preview.
- Display: every pixel of an inverted display is the flip of the upright
  frame, and an inverted component on it matches the upright pixels. Switching
  the flag plans a full refresh, and a later edit can use a partial refresh.
- Physical: inverted components and displays need a ghosting check on the real panel at the
  configured refresh rate. Keep this separate from desktop validation.
