# Inverted components

A component can be drawn white on black. Owners use this to emphasise one part
of the display, such as a header or the next departure. The agreed plan is in
[planning](../planning/inverted-components.md).

![Example layout rendered with the header and Luas card inverted](images/inverted-components.png)

This is an 800 × 480 frame from the Rust renderer with sample data. It is not a
photograph of the panel. The Luas card is stale on purpose, to show that the
status band stays readable after inversion.

## Data

`Component.inverted` is a boolean. A missing value reads as `false`, and `false`
is not written, so older layouts load and save unchanged. A rotating area must
not be inverted. Its items set `inverted` themselves, the same rule that applies
to `border`. Rust validation and the editor's `validRotation` check both reject
an inverted rotating area.

## Algorithm

```mermaid
flowchart LR
    A[Clear rectangle to white] --> B[Draw border, blocks and status band]
    B --> C[XOR every bit in the rectangle]
```

`draw_component` clears the rectangle when `inverted` is set, draws as usual, then
calls `Frame::invert`. For each row, `invert` XORs the first and last bytes with
masks for the partial edges and complements the whole bytes in between. An
800-pixel-wide component touches 100 bytes per row. Text layout, measurement,
clipping, reports and the glyph cache do not change. The readable display text
is the same for inverted and upright components.

`difference_bounds` compares frames as before. A change to `inverted` alone
reports the component rectangle, and the refresh controller treats it like any
other change to that area.

## Whole display

![The same layout with the whole display inverted](images/inverted-display.png)

`Layout.inverted` flips the whole frame after all components are drawn. The
header and Luas card are inverted too, so they flip twice and show black on
white. This is the same layout as the first image with only the display flag
added.

`Controller::plan` returns `Mode::Full` with `Reason::DisplayInverted` when the
old and new layouts disagree on `inverted`. The check comes after the
unknown-baseline, maintenance and partial-support checks and before component
hints. The editor shows the reason as "Whole display inverted".

## Editor

The Style tab has an **Invert colours (white on black)** checkbox after **Draw
component border**, in both the layout inspector and the design session. When
the component contains a QR code and is inverted, the editor warns that some
phones cannot scan a light-on-dark code. **Invert whole display (white on
black)** is in the **Display & pages** panel above the canvas. The preview is the server render, so it
needs no client-side drawing.

## Verification

- `rendering.rs`: every pixel inside an inverted component with unaligned edges
  and a stale band is the flip of the upright render. Pixels outside it do not
  change, and the difference bounds equal the rectangle. `false` is omitted
  when serialized.
- `rotation.rs` (core): an inverted rotating area fails validation, and an
  inverted item resolves as inverted.
- `rendering.rs`: an inverted display flips every pixel, and an inverted
  component on it matches the upright render inside its rectangle.
- `display.rs`: switching display inversion plans a full refresh with
  `display_inverted`, and the next edit can be partial.
- `editor.spec.ts`: the component checkbox saves `inverted`, the displayed PNG matches
  the preview, and turning it off restores the upright frame byte for byte. The
  display checkbox saves `inverted`, completes a full refresh with the expected
  reason, and turning it off restores the upright frame.

The ghosting caused by large inverted areas and whole inverted displays on the physical panel has not been
checked. That check belongs with the pending panel qualification runs.
