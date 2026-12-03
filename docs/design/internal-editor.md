# Positioned elements inside components

Owners can position text, data and clock elements inside a component.
**Position → Position elements freely** shows a cropped preview, the element list and the selected element’s properties.
The Rust renderer supplies the preview and the initial bounds for each element.

![Internal editor with text and a clock arranged inside a component](images/internal-editor.png)

This is an actual Chromium screenshot of the simulator. Selection boxes, handles,
and content boundaries are browser overlays and never enter the display image.
Icons, repeating lists, charts, plugin-supplied templates, and reusable saved
templates remain subsequent builder work.

## Model and geometry

The existing version-1 layout gains optional fields. Old files still load with
their original flow behaviour. The experimental application version remains
`0.1.0`. This extends the in-development contract and does not promise that an
older executable can read a positioned layout.

| Structure | Fields and rules |
| --- | --- |
| `Component.content_layout` | `flow` by default, or `positioned` |
| `TextBlock.rect` | Absent in flow mode. Required for every positioned element |
| `Component::content_bounds()` | Local rectangle after removing padding and any host data-status reservation |
| `BlockReport` | Stable block ID and measured content-local rectangle, or `null` for a hidden flow block |
| Browser edit context | Selected component ID, content-editing flag, selected element ID. Separate from persisted layout |

Positioned coordinates start at the top-left of the component's **content area**.
For a component at `(cx, cy)` with padding `p`, element `(x, y)` starts at display
pixel `(cx + p + x, cy + p + y)`. Content width is `width - 2p`. Content height
is `height - 2p`, less 18 pixels if any element binds a dataset field. This status
strip remains reserved even when all data is fresh.

Every element must be at least 8 × 8 native pixels and fit entirely inside that
content area. Internal rectangles may overlap: they share the component’s
redraw area, and their monochrome ink combines. Whole components still cannot
overlap. Rust validates bounds using 64-bit sums before drawing the frame.
The browser repeats the same geometry checks for immediate interaction feedback.

Moving an outer component moves its contents. Resizing preserves element coordinates and sizes. The editor checks each box after shrinking, increasing padding or changing text to a data source.
It rejects a change that would put any box outside the content area. Elements do not
silently shrink or move to accommodate those changes.

## Converting existing flow

Flow rendering remains unchanged: blocks use the content width and advance
vertically by measured text height plus the configured gap. The renderer also
reports each visible block's box, including glyph descenders and clipping.
Blocks beyond the content area have no box.

```mermaid
sequenceDiagram
    participant User
    participant Browser
    participant Renderer as Rust preview endpoint
    User->>Browser: Position elements freely
    Browser->>Renderer: Preview current draft layout
    Renderer-->>Browser: PNG and measured block boxes
    Browser->>Browser: Check draft and selection are still current
    Browser->>Browser: Validate boxes and record one undo entry
    Browser-->>User: Cropped component with editable elements
    User->>Browser: Drag, resize or change properties
    Browser->>Renderer: Preview positioned draft
    Renderer-->>Browser: Clipped pixels and render reports
    Note over Browser,Renderer: Save uses the existing revision-checked layout API
```

The browser copies these measured rectangles into the blocks and selects
`positioned`. Empty boxes receive an eight-pixel minimum height. Conversion
rejects hidden blocks or insufficient content space rather
than dropping content. The user can enlarge the component or adjust its text,
font sizes, and gap, then retry. A response cannot convert a draft that changed
while the request was running.

**Use vertical flow** removes the rectangles and restores block order and gap.
It is one undoable edit. Undo restores the exact positioned geometry. Opening
Edit individual elements again resumes that arrangement.

## Drawing and interaction

In positioned mode, Rust translates each local box to display coordinates.
It uses the specified font size and clips each glyph to its box.
Resizing reflows or truncates according to wrap/clip/ellipsis. It does not scale
the font. Data resolution, clock deadlines, warnings, and the host stale/no-data
band use the same paths as flow rendering. A new blank frame is composed each
time, so moved or removed elements leave no old pixels behind.

The browser crops the full Rust PNG to the selected component and fits it at up
to 200% zoom. Pointer deltas are divided by zoom and optionally snapped to an
eight-pixel grid. Each gesture retains its initial layout and last valid box.
An invalid proposal is red. Release keeps the last valid box. Escape or pointer
cancellation restores the initial layout. No neighbouring box moves.

Numeric placement, arrow keys, Shift-arrow movement, undo/redo, Save/Discard,
and current-versus-draft views follow the outer editor's rules. Delete removes
the selected element but preserves the required last element. Escape clears
element selection, then returns to the component view. New text/data elements
scan eight-pixel positions for a free box up to 128 × 30 pixels. Clocks use
128 × 60. Failure leaves the arrangement intact and asks the user to make room.

## Validation

The complete Rust check script passed on x86-64 Linux: 79 tests, formatting,
host/guest Clippy, and the compiled guest build. New model tests cover required
rectangles, collisions, touching edges, minimum size, integer overflow, padding,
status reservation, and shrink rejection. Renderer tests verify identical pixels
after measured conversion, clipped painting, cleared old positions, and reports
for hidden flow blocks.

All nine Chromium flows passed. Internal editing tests cover conversion, dragging, resizing, invalid drops, numeric and keyboard placement, and undo history.
They check adding data and clock elements, removal, flow restoration and rejected size reductions.
Other checks compare saved previews and verify persistence, hidden-block feedback and the reserved status area.
The screenshot waits for the matching preview response. Pi performance, Google
accounts, and physical-panel behaviour remain separately unvalidated.

See [operator instructions](../usage/desktop-editor.md#edit-inside-a-component).
