# Run the desktop editor

Run these commands from the repository root. The first builds the executable. The second starts the editor.

```sh
cargo build --locked -p paperphase
cargo run --locked -p paperphase -- serve
```

Open <http://127.0.0.1:8080> in a desktop browser. The executable contains the
compiled frontend assets. Node is not needed to run it. The default workspace is
`.paperphase/workspace.json`, created on first launch. The default layout leaves
space below the header/weather/agenda components for new components. Sample data
is fictional. With no registered modules the service makes no source API requests.
The host clock drives time/date blocks
and marks old fixtures stale. Add `--now 1700000000` for deterministic fixture
freshness. This also freezes time/date blocks until the service restarts. For the compiled
weather and headline integrations, see [weather/RSS setup](weather-and-rss.md).

For access from another LAN computer:

```sh
cargo run --locked -p paperphase -- serve --listen 0.0.0.0:8080
```

Open `http://<host-IP>:8080`. There is no login. Known host IPs, the machine's
hostname/`.local` hostname, and localhost are accepted. Reverse-proxy/custom
hostname configuration is not part of this slice. Binding LAN exposes the editor
to other users who can reach that port.

## Edit and save

1. **On display** shows the last completed simulator frame. **Edit layout** opens
   a separate draft. Select components on the canvas or in the strip below it.
2. Drag to move, or use the bottom-right handle to resize. Red means the proposed
   rectangle is invalid. Dropping it restores the last valid position. Snap uses
   an eight-pixel grid. Numeric placement and arrow keys allow exact adjustments.
3. Change content in **Content**. Use **Position** for geometry and **Style** for
   typography, spacing, borders and **Invert colours**. An inverted component is
   white on black, which makes it stand out. Use it for one or two components:
   large black areas can ghost more on e-paper. Some phones cannot scan an
   inverted QR code. A rotating area cannot be inverted, but each of its items
   can. **Minimum time between updates** sets how often a component's own area
   may update when its content changes. Choose 10 seconds for departures or a
   clock; other components keep the display default. To invert the whole screen, open **Display & pages** above the canvas
   and select **Invert whole display**. Inverted components then show black on
   white, so they still stand out. Switching it uses a full refresh. Blocks flow
   vertically. Fonts retain their size
   as the component changes shape. Data blocks select a dataset, field, and row.
   Rendering warnings and stale-data information appear below the blocks.
4. Use Undo/Redo or switch to On display to compare. Save writes the layout and
   starts a simulated refresh. Discard reloads the last saved layout. A tab with
   an outdated base revision retains its draft and asks you to discard before
   editing the newer layout.

| Key | Action |
| --- | --- |
| Arrow / Shift + Arrow | Move the selection by one / eight pixels |
| Delete | Remove the selected component |
| Ctrl/Cmd + Z | Undo (inside a text field, undo the last text edit) |
| Ctrl/Cmd + Shift + Z | Redo |
| Ctrl/Cmd + S | Save |
| Escape | Cancel a drag or clear the selection |

## Time, date, and quiet hours

In Edit layout, choose **Add component → Time & date**. It starts with separate
time/date blocks in
Europe/Dublin, using 24-hour time. Each block has its own timezone. Change both
when moving the entire clock to another timezone. Choose time, date, or both,
12/24-hour time, and long/short/ISO/weekday date formats in **Content**. Typography
and placement work like other blocks. With a real clock, time updates at minute
boundaries and date-only blocks at local date boundaries. `--now` freezes both.

**Device** opens quiet hours and starts a display draft if needed. Enable quiet
hours, choose a timezone and pause/resume times, then Save. Advanced refresh
policy is collapsed below the everyday controls. The interval may cross midnight. Equal start/end times
are rejected. Disable the checkbox to allow updates throughout the day. Undo,
Redo, and Discard include these settings.

During quiet hours, the header says **Quiet hours · paused** and On display keeps
the last completed pixels. Saved edits remain pending. At the end of quiet hours,
the newest saved layout is rendered with the current clock and freshness. Drafts
can still be edited and previewed while paused.

**Refresh display** evaluates the saved layout immediately. It respects quiet
hours and skips a refresh when pixels are unchanged. It does not fetch new API
data or render an unsaved draft. The simulator initialises its frame anew on
startup, so it does not preserve pre-restart pixels during a quiet period.

See the [clock and refresh design](../design/clock-and-refresh.md) for state and
boundary behaviour. See the [physical display guide](physical-display.md) for panel limits and maintenance intervals.

Use **Data sources** in the top bar for [connector-defined settings forms](connections.md).
These records save independently of layout drafts. Real services lead the picker.
Demo/testing connectors are under **Advanced: demo & test connectors**. The
Demo weather settings
descriptor is settings-only. The Temperature connector can
[run through a registered compiled module](compiled-connectors.md).

Refresh mode, reason and saved/displayed revisions are available in **Device**.
Configure component
requests and maintenance thresholds using the [refresh policy guide](refresh-controller.md).

## Edit inside a component

Select a component in **Edit layout**, then choose **Position → Position elements
freely**. For an existing positioned component, choose **Edit individual elements**.
This explicit action converts vertical content to positioned boxes using the
Rust renderer's measurements. If a block is hidden or its box does not fit, enlarge the component or reduce its font size or gap.
Then try the conversion again.

The canvas now focuses on that component. Select an element on the canvas or in
the strip below the canvas, drag it, or resize with its corner handle. **Element X/Y** are
relative to the content area, after padding. Numeric width/height and font size
are independent. Snap, arrows, Shift-arrows, undo/redo, and Save/Discard work here
too. **Add element** opens the picker for text, data or a clock inside the component.

Elements may overlap inside a component, but cannot occupy the hatched
data-status strip. Whole components cannot overlap. Increasing
padding, adding a data binding, or shrinking the component must leave every box
inside the available area. Resize or move its elements first when necessary.
Delete removes the selected element. A component must keep at least one.

**Back to components** returns to the full layout. **Use vertical flow** restores
automatic top-to-bottom arrangement. Undo recovers the positioned boxes. Escape
clears the element selection, and a second Escape returns to the full layout.
Save applies the complete layout and returns to **On display**. Plugin icon packs
are supported. Repeating lists and charts remain planned.

## Alternate layouts, fixtures, and backup

```sh
cargo run --locked -p paperphase -- serve \
  --state-file /tmp/paperphase-demo/workspace.json \
  --seed-layout examples/simulator/layout.json \
  --data examples/simulator/data.json \
  --now 1700000000
```

`--seed-layout` applies only when the workspace does not exist. Existing saved
layouts always take precedence. Stop the service before copying/restoring the
workspace. Copy custom snapshot files separately. Keep a backup before editing
JSON manually. Invalid state stops startup with an error. It is never silently
replaced. A `.lock` file alongside the workspace can remain after exit. The OS
releases its lock automatically. Only one service may own a workspace at a time.

To change the display profile, create a new workspace with the desired seed
layout. Changing panel identity/dimensions through this editor's save API is
rejected. No Pi hardware configuration is required for the simulator.

## Frontend development and verification

Use Node 24 or newer and pnpm 11.5.1. Build frontend assets **before** rebuilding
the Rust executable, because Rust embeds `web/dist` at compile time:

```sh
pnpm --dir web install --frozen-lockfile
pnpm --dir web build
cargo build --locked -p paperphase
sh scripts/check.sh
pnpm --dir web exec playwright install chromium
pnpm --dir web test
```

`web/src` is the editable TypeScript/CSS/HTML source. Commit the generated
`web/dist` files with source changes so Rust-only builds work without Node. CI
rebuilds them and checks for differences before running Rust and browser tests.
The browser suite starts/stops its own fixture service on `127.0.0.1:8097` and
uses a temporary workspace, local sources, and compiled temperature, weather,
and RSS guests. Run
`sh scripts/check.sh` first to build that guest. Set `PAPERPHASE_TEST_BINARY` and
`PAPERPHASE_TEST_PLUGIN`, `PAPERPHASE_TEST_WEATHER_PLUGIN`, and
`PAPERPHASE_TEST_RSS_PLUGIN` to absolute artifact paths when using a different Cargo
output directory. For screenshot updates:

```sh
CAPTURE_SCREENSHOTS=1 pnpm --dir web test
```

This updates screenshots under `docs/design/images`, including the editor,
quiet hours, connection settings, compiled data, internal element editing, and refresh policy. Playwright
failure traces and local workspaces are ignored by Git. Rust checks need the
compiled guest target and loopback access as described in
[foundation-harness.md](foundation-harness.md). These are desktop checks. They do
not establish Pi memory/performance, Google OAuth, or physical panel support.

For compact designs before placement and reusable plugin designs, see
[the component designer guide](component-designer.md).
