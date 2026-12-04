# Changelog

## Unreleased

## 1.5.0 — area partial refresh and clocks

### Partial updates per area

Partial updates are now counted for each component's area. A full refresh follows
once any one area has had 10 partial updates, instead of after 3 partial updates
anywhere on the screen. On the partial panel profile, partial updates can start 10
seconds after the previous operation. Full refreshes stay at least 3 minutes after
the previous full refresh, and restart recovery keeps its 3-minute floor.

Each component has a **Minimum time between updates** in the Style tab, from 10
seconds to 1 hour. A component updates its own area when its content changes, no
more often than that. Components without a setting keep the 3-minute default.
When some changed components are not due, the panel receives the due components'
new pixels and the others keep their displayed pixels until their time comes.

### Digital and analog clocks

The add-component picker has **Digital clock** and **Analog clock**. The analog
face is a new built-in block kind drawn by the renderer, with hour marks, hands
and optional numerals. Both clocks update every minute.

See the [plan](docs/planning/area-partial-refresh.md) and
[design](docs/design/area-partial-refresh.md).

Desktop validation passed `sh scripts/check.sh` with 257 Rust tests and 18 Python
tests, and 78 Chromium tests. Ghosting from 10 partial updates per area at
10-second spacing has not been checked on the physical panel.

## 1.4.0 and RSS headlines 1.1.0 — a full page of headlines

### RSS feeds no longer run out of work budget

An RTÉ News feed never loaded on the Pi. The RSS binding had no work budget, so
it used the default ten million fuel. Parsing the 38 KB feed used nine million,
and feeds over about 42 KB failed. Fuel limits the instructions a plugin runs,
so a faulty plugin cannot occupy the CPU.

The shipped RSS binding now registers 1 MiB responses and 500 million fuel. RSS
headlines 1.1.0 shows up to 20 headlines, enough for a full page, and reads
feeds up to 1 MiB. It stores the combined `headlines` text once, in the first
row, and keeps it within the 4,096-byte text limit. Combined headline groups
also allow 20 lines within the same limit.

### Failures name their cause

A failed fetch now says why, where the host knows: an HTTP status, an
unreachable source, a response that is too large, or a feed that needed more
work than the plugin's budget. Before, every failure showed "Connector fetch
failed". Saving changed settings also clears the failure backoff, so new
settings are tried straight away. The connector's minimum interval and provider
`Retry-After` limits still apply.

Desktop validation passed `sh scripts/check.sh` with 253 Rust tests and 18
Python tests, and 77 Chromium tests. A runtime test measures the shipped budget against a 1 MiB feed of
article text (54 million fuel) and a 512-item news feed (73 million fuel). It
also checks that a response over the cap and an exhausted budget are each
reported as their own cause. The owner's Pi loaded the RTÉ feed after its
binding received a budget. The new plugin and host are not yet on that Pi.

### Documentation versioning

Documentation-only commits no longer increment the host version. They are
recorded here until the next versioned commit.

## 1.3.0 — remove the printable frame and clarify release tags

Removed the OpenSCAD frame, its design and printing guides and its preview
image. The owner uses a separate enclosure design, which will be added later.
The 1.1.0 entry below describes the removed files.

The release guide now names the `v*.*.*` tag rule for the `pi-release`
environment. It also explains the error that a branch rule with that pattern
causes. The v1.2.0 publish job failed this way before the rule was corrected.

## 1.2.0 — inverted components and display

### Inverted components and display

Components can be drawn white on black with **Invert colours** in the Style tab.
The renderer flips the component rectangle after drawing, so borders, text,
icons and the stale-data band stay aligned and readable. A rotating area cannot
be inverted, but its items can. The editor warns that inverted QR codes may not
scan. **Invert whole display** in **Display & pages** flips the whole frame.
Inverted components flip again, so they stay in contrast. Switching it always
uses a full refresh with the reason `display_inverted`. See the [plan](docs/planning/inverted-components.md) and
[design](docs/design/inverted-components.md).

Desktop validation passed `sh scripts/check.sh` with 249 Rust tests and 18
Python tests, and 77 Chromium tests. Ghosting from inverted components and
whole inverted displays on the physical panel is not yet checked.

## 1.1.0 — documentation rewrite and printable frame

### Public documentation and product reviews

Rewrote the operator, design and planning guides in plain technical English.
The README introduces the display, links to the documentation and shows the release and main CI badges.
The service examples, embedded recovery help and its screenshot use a generic Pi account and installation path.

Two independent Chromium reviews cover desktop and phone layouts, keyboard and touch input, error handling and assistive-technology semantics.
The [UI report](docs/planning/ui-review-2026-12-01.md) records the findings and acceptance checks.
The [architecture report](docs/planning/architecture-review-2026-12-01.md) includes local reproductions for mixed-zone all-day events and relative module paths.

All 350 local documentation references resolved. Desktop validation passed 238 Rust tests, 16 Python tests, 62 Chromium tests and the three Google callback checks. The reviews used local fixtures. Hardware and live Google accounts were outside their scope.

### Printable landscape e-paper frame

Added a parametric OpenSCAD bezel, electronics case and removable cover for the
7.5-inch Waveshare panel. The perimeter seat and outer screw rim capture the
glass with a rear gap. Independent Pi Zero and Driver HAT islands, an adjustable
flex passage and two edge-open access notches support measured hardware layouts.
Added an exploded hardware preview and a measurement and printing guide.

OpenSCAD 2021.01 rendered the seated and exploded assemblies and exported all
three default parts. Each STL had one connected closed mesh with consistently
oriented edges and its base at Z = 0. Alternate flex sides, board rotation and
both board-post options rendered. An aperture crossing the edge seat triggered
the intended assertion. Printing, glass clearance and fit against physical
boards, cables and connectors remain unverified.

## 1.0.0 — first stable release

The first stable host includes a managed ARM64 bootstrap, signed baseline plugin packages and installed plugin registrations. Existing Pis can update through the stable channel. First-party code, SDK, examples and docs use PolyForm Noncommercial 1.0.0 with Odd Orbit Software attribution. The plugin ABI remains `paperphase_v0`.

The versioned handbook covers first installation, editor design, sources, maintenance, architecture and standalone plugin development. Each published host version keeps its own documentation. Desktop verification covered the full workspace checks and 75 browser tests. A fresh managed simulator loaded ten baseline connectors. The standalone tutorial compiled a guest outside the workspace, rendered its message and produced a signed package.

## Foundation.15

This experimental host release includes the ten editor and recovery fixes below.
The bootstrap also includes the local HTML guide for the supervisor. Desktop
validation passed 75 Chromium tests, 244 Rust tests and 16 Python tests.

### Put recovery actions beside their errors

The accounts view can retry Google status in place. A failed update links to SSH recovery on the available service. Browser fixtures exercise both errors.

### Explain publisher fingerprint mismatches

An incorrect full fingerprint identifies the field and explains the mismatch. The install control stays disabled until the input matches. The plugin installation test checks both states.

### Serve the local recovery guide as HTML

The build converts the operator guide to responsive HTML. The app and supervisor serve the same artifact. Browser and HTTP tests check the phone layout, headings, commands and content type.

### Describe the last acknowledged display frame

The renderer provides readable values for the displayed frame. The editor fetches them on demand. The driver restores the description only when it matches the completion receipt. Tests cover a queued layout, QR content and a mismatched receipt.

### Restore keyboard focus across editor views

Source, plugin and design views focus their entry controls and return focus on exit. Owners can switch away from pristine source forms. Browser checks cover switching, dirty-form protection and cancellation.

### Keep Device browsing out of layout editing

Checking software and settings preserves the saved display view. Changing a refresh setting starts its draft. The browser test follows both paths.

### Restore open source controls after retry

Refreshing plugin metadata updates the current source list and open picker. The retry test interrupts discovery, restores the response and checks Configure in place.

### Show connection loss on narrow screens

A visible service status reports an interrupted poll even when the header collapses. The reconnect test checks that the editor retains the unsaved title.

### Allow swiping over the displayed frame

Touch dragging is confined to editable handles and components. The phone regression swipes over the read-only frame and checks that the page scrolls.

### Keep all four canvas corners reachable

Fit centers the frame. Zooming preserves access to the top and left edges, and scrolling reaches the opposite corner. Chromium checks all four bounds.

## Foundation.14 and Google Calendar 0.1.1

The host release includes the code-quality fixes below. Existing installations
can update the calendar guest separately to retain civil dates in new snapshots.
The bootstrap contains the revised supervisor. Replace the supervisor on existing
Pis to get its rollback and storage changes.

### Check update space and prune superseded jobs

Update all checks space for known downloads, backups and recovery on Linux. Offline prune previews older successful artifacts and requires --apply to remove them. Tests cover low space, an interrupted cleanup, active and previous slot protection, unexpected links and subsequent recovery.

### Keep the plugin slot needed for recovery

A successful plugin replacement or uninstall retains the previous Wasm slot. The supervisor integration test validates its manifest and files after uninstall.

### Scope destructive commands to the editing surface

Device opens the shared draft directly. Discard confirms changes that are hidden on another surface. Delete and Backspace act only within the canvas or component list. Browser tests cover cancel, confirm, normal deletion and undo.

### Share atomic replacement for saved records

Both record writers use the same synced temporary-file replacement. Tests exercise rename and post-commit sync failures and both 1 MiB formatting boundaries.

### Index built-in connector bindings once

The official catalog shares one parsed lookup table. Callers still receive an independent binding for local overrides. Tests check the temperature example, standard plugins and an unknown ID.

### Skip unchanged layouts during editor polling

The editor sends a process and revision token with its state poll. The host includes the layout on a cache miss, while clients without a token keep receiving the full state. The API regression checks both responses.

### Show release lookup errors for individual plugins

Catalog rows carry each lookup error through to the editor. A browser fixture checks a failed lookup, an empty channel and an installable release in the same response.

### Search all bounded release pages

Discovery considers up to 200 published records per repository and removes repeated tags across pages. A regression test puts a higher plugin version on the second page. Advanced update options explain the search limit.

### Preserve calendar dates in combined agendas

All-day events retain their dates and exclusive end dates. The combined agenda groups by UID and civil date and reads old timestamp-only snapshots in their source zone. Calendar tests cover recurrence, privacy, mixed guest versions and daylight-saving transitions.

### Recover interrupted private-data swaps

Rollback prepares the restored cooldown before displacing live data. It records displaced data at a retryable path and returns it on a failed publish. Filesystem tests cover a broken journal, a failed rename and an interrupted swap.

### Resolve plugin modules beside their bindings

The supervisor setup uses the host’s base directory for relative module paths. The inventory test covers absolute paths and two modules with the same filename.

Current development version: `0.1.0`. The earliest stable stage has not been
reached; minor-version increments per commit begin after that milestone.

Owner accepted the component designer and authorized its commit, merge to
`main`, and GitHub push. This publication also includes the previously local
UIUX redesign commit. Foundation version remains `0.1.0`.

### Plugin manager layout

The installed list and catalog now align their rows with the Device panel
heading. Each row groups its actions and separates them from the next plugin.
The repository form uses the editor's labeled fields and checkbox spacing.
On narrow screens the actions move below each plugin, and long URLs and
publisher fingerprints wrap inside the panel.

Chromium rendered both views at 320, 390, 850 and 1920 pixels. Layout checks
verified panel padding, row separators, action spacing and horizontal fit.
The install, publisher fingerprint, uninstall and older-supervisor browser
tests passed against the rebuilt editor.

### Foundation.12 release picker ordering

Host and plugin release menus now put the highest semantic version first and
select it by default. Numeric prerelease identifiers sort in version order.
Equal-precedence builds and unversioned tags keep their relative discovery
order. Unversioned tags appear after versioned choices.

A regression covers foundation.9 through foundation.11, stable and prerelease
versions, connector-prefixed tags, bare versions, and build metadata. Chromium
checked the public ARM64 release list against a disposable supervisor and
selected foundation.11 ahead of foundation.10 and foundation.9. The single-
target API returned the same order as the all-target check.

### Foundation.11 plugin installation and removal

Added Device → Plugins for first-time installation from the official catalog or
a compatible public GitHub repository. External installations require a
publisher fingerprint and a signed connector contract. Installed plugins join
the ordinary updater. Uninstall lists affected sources, layout components and
saved designs and retains their state for a compatible reinstall.

The supervisor commits runtime and update registrations alongside release slots.
It checks plugin presence after restart and restores the previous generation
on failure. Existing devices need a one-time supervisor upgrade. The operator
guide includes that procedure and the third-party catalog and package formats.

Desktop coverage includes a signed second-publisher fixture, permission-change
rejection, interrupted removal, and the official QR install/uninstall/reinstall
cycle on a disposable supervised service. Chromium exercises plugin review,
fingerprint entry, uninstall confirmation and older-supervisor guidance. The
owner's physical Pi is reserved for a later installation.

### Foundation.10 editor recovery after an update

The editor clears temporary update-lock messages and restores its controls
when the Pi accepts changes again. A draft preview interrupted by the lock
resumes with the latest unsaved content. Saves and manual refreshes still
require an explicit click.

Chromium tests kept the tab open through a simulated restart, checked that an
unrelated display error stayed visible, and verified that an interrupted
preview recovered with its draft intact. The reported Pi returned a finished,
healthy update and an unlocked workspace before the editor fix was published.

### Foundation.9 virtual display smoothing

The browser uses normal image filtering for zoomed display and draft previews.
Chromium screenshots from the built editor showed intermediate gray edge pixels
at 70%, 130% and 200%. The aligned 100% preview stayed black and white. The
source PNG kept the same SHA-256 and one-bit depth at every zoom level.

### Offline QR code plugin and GPIO button plan

Added the independently versioned `qr.code` connector, QR source template,
host rendering block and format-specific settings for web, text, Wi-Fi, email,
telephone and SMS codes. The guest runs without an HTTP grant and publishes a
packed matrix. Wi-Fi passwords use the secret field. The editor and display
draw a square grid with a four-module quiet zone at integral scale.

The full foundation harness and 57 Chromium tests passed. A renderer regression
checked whole modules, the white margin and refusal to draw a clipped code.
Browser coverage creates a Wi-Fi source and places its QR on the saved display.
ZBar independently decoded all six formats from compiled-guest preview PNGs,
including Unicode and escaped Wi-Fi fields. Phone scanning on e-paper and
registration on the owner's existing Pi remain to be checked.

Recorded the proposed four GPIO inputs, candidate header pins, configurable
page/refresh actions and the on-device checks needed before wiring.

### GitHub Actions runtime

The checks and Pi release workflows now pin the official Node.js 24 actions
for checkout (7.0.1), Node setup (7.1.0), artifact upload (7.0.2) and download
(8.0.2). Verified each release commit’s declared runtime and workflow inputs.
The embedded editor build already uses Node.js 24.

### Foundation.7 display refresh timing

Refresh display, physical startup, the Updating notice and the return to saved
content receive one priority refresh. The qualified partial V2 profile skips
its normal three-minute timer for those requests. Automatic content retains
its configured spacing. The driver serializes transfers, waits for BUSY and
power release, and enforces persisted deadlines after failure, interruption,
rollback or an upgrade from an older host. Matching pixels consume the request
without flashing unless the controller needs a recovery or cleanup refresh.

Desktop regression coverage exercises the refresh endpoint, update notices,
physical-adapter acknowledgements, routine spacing and durable recovery delays.
The complete foundation harness and editor build passed. The browser suite
passed its other 55 cases, and all physical-profile cases passed on rerun after
updating the assertion for the new Device settings text. Physical timing for
this release awaits installation and observation on the Pi.

### Foundation.4 display text and bulk updates

Panel text defaults to DejaVu Sans Bold. The renderer measures the selected
face and caches its glyphs independently. Existing text keeps its pixel size,
and owners can select Regular for individual items.

Update all selects available upgrades on the chosen release channel. The Pi
records the selected tags, updates plugins one at a time and updates the host
last. Each next step waits for the supervisor's health acknowledgement. A failed
job stops the batch and retains earlier successful installations.

Desktop validation covers the full repository check, actual bold/regular
raster output, update planning and rollback, the embedded editor build, Google
callback tests and the browser suite. Panel readability and a multi-package
update on the owner's Pi still need physical verification.

### Foundation.5 combined RSS headlines

The RSS connection form accepts a group name. The Combined headlines template
merges enabled group members' caches, includes publisher labels and limits the
number of stories using the bound feed's setting. Changing only the group keeps
the connection's existing data, fetch state and deadlines. The host can run the
template with the RSS plugin already installed on the Pi.

Coverage includes RSS and Atom date ordering, duplicate links, missing sources,
empty successful feeds, and placing the group template in the editor. Physical
readability and the owner's actual feeds still need a device check.

### Foundation.6 scheduled display pages

Entire pages can rotate in a saved order, with a dwell duration and an optional
daily time window for each page. Unassigned components stay pinned. Components
on different pages can reuse screen space. The editor previews individual pages,
sets their windows and timezone, and saves through the normal layout draft.

The display controller checks time and eligibility before presenting queued work.
Page dwell starts on acknowledgement and respects quiet hours, hardware spacing
and failures. When every window is closed the display shows the pinned items.
Older layouts keep their single-display behaviour.

Validation includes the full repository checks and Chromium editor suite,
overlapping rectangles on different pages, repeated local hours, overnight
windows, pinned-only output and reopening a page without a layout save.
The owner can verify cadence and readability on the physical panel.

### Stabilise refresh tests and preserve design-library focus

The RSS main-branch check failed while inspecting an active simulator operation
after two saves. The simulator had already acknowledged that operation. Two
scheduler tests now control acknowledgements explicitly. They check that the
first frame remains visible until acknowledged, only the newest queued save
runs next, and quiet hours hold subsequent work.

Two earlier browser runs lost focus when a delayed design-library response
replaced the focused Create design button. The editor restores focus to the
replacement control. A deterministic browser test holds the library request
until the button has focus, then verifies that Enter opens the designer. A
Chromium comparison reproduced the focus loss with the previous editor and
verified the corrected interaction.

The full check passed with 228 Rust and 16 Python tests, along with Clippy,
formatting and nine Wasm builds. All 56 browser tests passed. Both controlled
scheduler scenarios also passed five consecutive runs.

### Shared Google onboarding

Merged/pushed the tested release branch to `main` at `a3c36bd`, then implemented
this work on `google-onboarding`. Foundation version stays `0.1.0`.

- Lead Google accounts with Connect with Google, optional account naming, two
  read-only permissions and a public privacy link. Return to calendar creation
  with the newly connected account selected. Reconnect targets the original
  account/client method; dependent calendar sources must be removed before
  disconnect. Mobile setup keeps the task ahead of the source list.
- Extend the owner-operated callback with bounded, expiring shared sessions,
  Pi-only capabilities, PKCE-bound one-use tickets and stateless HMAC renewal
  proofs. Keep the confidential shared client/signing key on the VPS. Exchange
  and renewal process tokens transiently; event reads remain direct Pi-to-Google.
  Preserve the original private-client relay and stable account handles.
- Seal local credential writes with ChaCha20-Poly1305 and a separate mode-0600
  local key. Legacy stores remain readable and seal on their next successful
  write. Whole-directory update backups retain the matching key. Document
  plaintext legacy backups and manual downgrade compatibility limits.
- Add Advanced Web client JSON preview/import with explicit save, registered
  callback selection, masked secrets and no browser persistence. Ignore file
  token/auth endpoints, reject installed clients and preserve manual setup.
- Add script-free hosted help/privacy/recovery pages with GitHub issues support,
  a Compose secret override and an allowlisted, checksummed container-source
  bundle. Document upgrading the existing Compose project and Google operator
  setup without accessing the owner's sensitive VPS or real client JSON.

Verification: `sh scripts/check.sh` passed (221 Rust and 13 Python tests, Clippy,
formatting and all nine Wasm builds); `pnpm --dir web build` passed; all 53
Playwright tests passed on isolated port 8101. All 11 Node callback tests passed.
Docker image build and read-only, network-isolated container checks passed with
synthetic mounted secrets: health/readiness, public pages, callback denial,
replay, invalid renewal, image secret exclusion and log redaction. Shared Compose
validated and all 22 bundle entries/checksums were verified.

Opened 13 desktop/mobile/state captures, including the owner's earlier 1858px
width. The owner confirmed the flow is clear. A fresh independent Impeccable
review accepted the captured UI and requested one PRODUCT.md truth correction;
its verdict pass scored that fix resolved (`ship` at that scope). DESIGN.md and
its token sidecar remain the incumbent authority. The source CSS hook was clean;
public-page detection found only the approved paper palette, narrowly suppressed
for those three HTML files. No unrelated findings were suppressed or left open.

Shared VPS deployment, Google branding/verification, real shared consent and
renewal, native Pi performance and optical panel validation remain pending.
Existing live private-client acceptance is not evidence for the new shared flow.

### Version plugins independently

Published foundation.3 from `e2bcb99` using the tag workflow. The GitHub check,
native ARM64 build and publish jobs passed. All 24 public asset digests, ten
Ed25519 signatures, payloads, sidecars and the bootstrap inventory verified
after download. The shared VPS readiness check passed. Real shared consent,
token renewal and an owner-confirmed Pi install remain separate.

Each plugin now declares its own Cargo version, initially 0.1.0. A matching
connector/version tag signs one plugin package. New application tags ship an app
update and a complete versioned bootstrap. Existing foundation packages and
installed state remain compatible. Discovery shares pages per repository and
continues past unrelated releases to find less frequently updated targets.

Validated independent packaging with a test publisher: weather 0.2.1 alone,
three mismatched tags rejected and a 0.1.0 bootstrap with nine plugin versions.
Workflow lint passed. The full foundation harness passed, including independent
discovery and a managed 0.2.1 plugin install retaining host version, grants,
cache and cooldowns. No production plugin version was advanced.

### Automate signed Pi foundation releases

Annotated foundation tags now trigger the repository checks and a native ARM64
build. A tag-scoped GitHub environment signs the application and nine plugins
with the installed publisher identity. GitHub publishes the experimental release
after checking every draft asset digest. The bootstrap and update packages keep
the foundation.2 asset names. Foundation application version remains `0.1.0`.

Local verification built the ARM64 onboarding binaries, passed workflow lint,
and matched the 24 asset names and bootstrap file list against foundation.2.
All 10 package signatures, embedded payloads, manifest sidecars and checksums
verified. Installing the new application and testing shared consent on a Pi
require the published package and an owner-selected Google account.

### Center the physical Updating notice

The owner confirmed the real GitHub update notice on the panel and requested
centering. Center each text line horizontally, measure the rendered ink (including
wrapping/font bearings), then center the heading and supporting copy vertically
as one group. Keep existing wording, sizes, full-refresh acknowledgement and
restart/cooldown behavior. Verify unclipped ink and centering on 800×480 and
320×240 renderings. Published `v0.1.0-foundation.2` from commit `e734554` for
this visual refinement; application/workspace version remains `0.1.0`.

Verification: `sh scripts/check.sh` passed 217 Rust and 13 Python tests. Actual
compiled-app 800×480 and 320×240 maintenance frames were inspected; the fresh
Impeccable reviewer returned `ship` for centering, hierarchy, margins and clipping.
The ARM64 release build passed; both branch/tag GitHub checks passed, including
all 50 web flows. No web UI source or design tokens changed in this refinement.
The Pi installed the app and Open-Meteo weather plugin from the published GitHub
release through the UI. Both reached healthy after Updating acknowledgement,
backup and restart. Downloaded package hashes matched the audited public assets.
The final full refresh restored owner revision 5 without error. Layout, binding
and installation fingerprints remained unchanged. The owner confirmed that the
notice was centered/readable and the restored weather information/icons looked
correct. All 24 assets in each pre-release matched GitHub SHA-256 values before
publication; publisher private keys and device credentials stayed private.

### Publish the first experimental release

Published `v0.1.0-foundation.1` from commit `2f92ef7` on `release-updates`, retaining
application and workspace version `0.1.0`. The release targets 64-bit Raspberry Pi
OS / Linux ARM64 with glibc 2.41 or newer and includes signed app/all-nine-plugin
packages, public manifests/checksums and a separate bootstrap supervisor. Normal
update checks exclude it unless experimental releases are explicitly enabled.
Publisher private keys and device/Google state remain outside source/assets.

Pre-publication verification on 2026-11-21: the required `sh scripts/check.sh`
passed again with 216 Rust and 13 Python tests; embedded UI assets rebuilt.
All 50 browser flows passed against the optimized native release build. The
initial debug harness exceeded its startup deadline during concurrent release
builds; no source change was needed for the optimized-browser qualification.
All 24 GitHub asset SHA-256 digests matched the locally audited files, including
independently verified Ed25519 packages. The normal channel excluded the release;
the real Pi browser found all ten targets after opt-in. The app downloaded from
GitHub, verified and restarted healthy after an Updating acknowledgement and
complete backup. A full refresh restored owner revision 5; layout, bindings and
installation fingerprints stayed unchanged. The owner confirmed the Updating
message on the real panel. The weather-plugin network path passed in the
centered follow-up. Branch CI passed; the first tag attempt hit one designer-focus
assertion (49/50 browser flows), then its rerun passed all checks.

### Update from signed releases through Device

- Added Device → Updates for the app and registered plugins: explicit checks,
  installed/selected versions, notes, restart confirmation and progress. Normal
  releases are the default; experimental pre-releases, a specific GitHub URL
  and signed package upload are separate Advanced controls. Layout drafts stay
  available and block activation until saved/discarded.
- Added bounded Ed25519-signed portable packages with repository/release/build,
  platform/ABI/state identities and exact payload hashes. Reject tampering,
  unsupported schemas, paths, hooks, caches and trailing bytes; preflight native
  capabilities and portable Wasm imports/exports before requesting maintenance.
- Added an independent supervisor, durable transactions, private-state backups,
  immutable slots, child/launch-specific health checks and startup rollback.
  Interrupted activation recovers independently of the app. Retained backups
  and an SSH command support unsuccessful rollback. Host plugin grants and
  persisted provider cooldowns remain intact.
- Route Updating through the serialized display worker and require its successful
  acknowledgement before stopping. Hold normal output and provider/reference
  fetching through startup probation; restore according to saved quiet hours
  and physical limits after approval. Keep supervisor progress/help available
  while the main app restarts.
- Added public publisher keys, private-path signing/configuration tools and a
  managed systemd template. Private signing material is ignored and never
  bundled. Documented package/recovery algorithms, owner/operator instructions
  and actual compiled desktop/mobile screenshots with provenance.

Desktop verification: `sh scripts/check.sh` passed 216 Rust and 13 Python tests.
Process tests covered valid core/plugin activation, incompatible/corrupt package
rejection, failed-start rollback and interrupted-supervisor recovery; installed
plugin execution retained host grants, cached data and cooldown. All 50 distinct
browser flows passed across the existing suite and updater regressions. The
ARM64 release build passed. Fresh UX review returned `ship` for its four resolved
fixes: control focus, progress visibility, subsection selection and documentation,
including bundled help at both widths.
Pi verification: signed local plugin/app packages were uploaded through the real
browser and reached healthy after acknowledged physical Updating frames and
completed backups. The plugin's normal frame returned with sample value 24.
A deliberately failing signed native build rolled back to both previous slots
and compatible private state under the actual managed systemd permissions;
the browser reconnected and showed Previous version restored. Same-host browser
reads of the independent supervisor succeeded. Panel refreshes kept the
180-second floor. The owner layout hash remained unchanged during the isolated
synthetic test. The regular managed service completed a full recovery refresh of
revision 5 and returned idle without error; both regular services are active and
the main service remains enabled. Real browser release discovery succeeded for
all ten targets, with no releases available; independent help returned 200.
Optical confirmation of Updating readability/retention is still pending.
GitHub discovery found no published releases; real release download/activation
requires a separately authorized first signed release. Foundation remains `0.1.0`.

### Show components in turns

- Added fixed rotating areas containing up to eight independent component
  copies. Kept top-level non-overlap, member geometry/bindings, readable text,
  and the normal renderer's clock, icon, missing/stale-data and privacy behavior.
- Added an owner-editable five-minute default, pause/keep-showing, reorder,
  remove, move-from-display, saved-design copies and creation/editing through
  the existing designer. Incompatible items require explicit resizing or
  editing; pinned neighbours stay put. Member and area update preferences
  retain the existing shared cleanup overrides.
- Kept Previous/Next preview independent of saved state and physical output.
  Draft history, Undo, Discard, focused input protection and explicit Save work
  across member operations. Restored picker focus and disclosure open state.
- Anchored dwell to successful presentation acknowledgement, including logical
  identical-pixel transitions. Same-item data/maintenance updates do not reset
  dwell. Quiet hours, retry gates and count/time full cleanup use the existing
  serialized controller; missed turns never replay after quiet hours/restart.
- Added a validated preview-selection request and live acknowledged/candidate
  status. All inactive members and aggregate stored text remain validated.
  Documented behavior in `docs/design/component-rotation.md` and owner steps in
  `docs/usage/component-rotation.md`; kept foundation version `0.1.0`.

Desktop verification: `sh scripts/check.sh` passed 203 Rust and 11 Python tests,
including dwell/acknowledgement, identical images, quiet-hours resume, failed
switch recovery, pinned pixels, inactive validation and saved-definition restart.
The 39 existing browser flows passed; all six rotation flows passed after fixing
an open-disclosure regression and making test observations wait for Save.
The ARM64 release build passed. Fresh Impeccable review scored its four requested
fixes resolved (first viewport, preview truth, focus, documentation), with `ship`
for that batch; the per-item Style preference also passed its narrow review.
Physical verification: an isolated V2/Rev2.3 test completed A → B → A with
300-second dwell and two partial operations (240×72; 0.422/0.417-second
waveforms). The final A matched the first output exactly; every changed pixel
stayed within the rotating area. The owner confirmed clean readable transitions
and unchanged pinned information. The live layout file hash was unchanged and
the tested build installed for normal service restoration, carrying forward the
physical cooldown. The recovery full refresh acknowledged original revision 5
and returned the regular service to idle without error. Longer-duration panel and provider/account qualification
remain separate.

### Enforce screen-wide cleanup for component preferences

- Exposed each component's existing Automatic / Partial when possible / Full
  screen preference directly in Style, with clear screen-wide override wording.
  Evaluate actual changed pixels so an untouched full-preferring component
  between changed neighbours does not force their update to full.
- Added physical-profile count/time maintenance independently of data changes.
  Static screens still receive full cleanup; the shared count resets only on
  successful full acknowledgement. Metadata-only saves and unchanged-pixel
  shortcuts cannot discard overdue cleanup.
- Wake pending workers when health becomes due. Cleanup and recovery override
  soft owner throttling while hardware spacing, retry and quiet hours remain
  enforced. Overdue quiet-hours cleanup resumes with the newest content.
- Kept the qualified three-partial limit and conservative 30-minute ceiling for
  the partial profile. These are Paperphase policy choices, not a prescribed
  vendor 15/30-minute schedule. Device shows effective limits, bounds advanced
  inputs to the profile and explains the shared count/static cleanup.

Verification: `sh scripts/check.sh` passed 192 Rust and 11 Python tests,
including static deadlines, count-only cleanup, mixed preferences, throttled-worker
wakeup, failure recovery and quiet hours. All 39 browser workflows and the ARM64
release build passed. The Impeccable reviewer returned `ship` for the narrow
desktop/mobile control extension; the owner confirmed its wording and placement.
The new build is installed on the Pi with scheduled cleanup enabled, the same
three-partial/30-minute limits, preserved revision 5 and both units active/enabled.
The deployed build completed full startup recovery with no error and revision 5
preserved. Accelerated static-content timing checks remain separate from physical
observations. Version remains `0.1.0`.

### Enable bounded physical partial updates

- Added explicit `--display waveshare-v2-partial` for the confirmed panel,
  retaining the safe full-only profile and simulator default. The shared
  controller enforces 180-second spacing/retry, at most three partials, a 40%
  area limit and a 30-minute full-refresh age when content changes. Startup,
  unknown baseline and failure still recover with a full refresh.
- Added cold/wake partial transfers with row-stride cropping and exact region
  length in place of the pinned vendor method's full-frame padding. Validate
  unchanged outside pixels, previous/target hashes, region, payload length,
  BUSY, sleep and power release before advancing the completed receipt.
- Added an opt-in qualification wrapper preserving saved layouts and private
  completed receipts, with shared hardware ownership, durable cooldown
  reservation, bounded workers and an overall 130-second deadline. Reversal,
  clearing and re-addition run in separate power-releasing processes; observation
  gaps can be extended to 15 seconds without leaving the panel energised.
- Added profile-specific Device guidance and a generic queued-update caption,
  preserving the existing desktop/mobile design. The supplied test-Pi unit now
  selects the explicit partial profile; full-only rollback remains documented.

Desktop verification: `sh scripts/check.sh` passed 185 Rust tests and 11 Python
adapter/qualification tests; all 39 Chromium workflows and ARM64 release build
passed. New contracts cover partial dispatch, exact rectangle and both frame
acknowledgements, retained receipts after mismatches, cold partials without a
hidden full refresh, cropping, isolation, cleanup and private durable writes.
The UX finish reviewer returned `ship` for the narrow profile-guidance extension.

Pi qualification: the first 160×48 partial took 0.418 seconds (960 bytes), with
full baseline 5.746 seconds and complete bounded operation 9.178 seconds. The
owner confirmed correct polarity and unchanged outside content. Two four-partial
cold/sleep/wake sequences completed at approximately 0.412 seconds per transfer
(3.226 seconds including process startup/sleep). The owner confirmed reversal,
clearing, re-addition and unchanged outside content during the slower sequence.
The real app completed a 12-minute cycle: startup full, three automatic partials
(0.491–0.497 s, 664–728×190 regions), then a full refresh for `partial_limit`
(5.744 s), resetting the counter to zero. No errors occurred; the layout revision
stayed unchanged. The owner confirmed the integrated image and clean maintenance
result. Both services remain active and boot-enabled. Longer
lifetime ghosting/power, fast waveforms, physical quiet-hours and interrupted-power
checks remain open. Version remains `0.1.0`.

### Connect automatic Waveshare V2 full updates

- Added an explicit physical backend for the confirmed 800×480 monochrome
  Waveshare 7.5-inch V2 / Rev2.3 HAT. It reuses the compositor, desired/completed
  queue, source/clock scheduling and quiet-hours gates. The default stays the
  simulator; the hardware profile enforces full refreshes at least 180 seconds
  apart with the same retry floor.
- Added a pinned, isolated Python adapter with bounded BUSY waits, watchdog,
  exact-frame acknowledgement, shared hardware ownership and sleep/power
  release. Private writable worker directories support lgpio notifications
  under the read-only service filesystem.
- Persisted conservative attempt deadlines before GPIO access and private
  completed-frame receipts after success. Restart restores a labelled reference
  image, honours cooldown and requires full recovery. Failed updates retain the
  reference; recovery-storage failures have a separate warning. Graceful shutdown
  drains the active bounded operation.
- Distinguished physical pending, completed and unconfirmed images in the editor;
  added full-refresh guidance. Added boot-enabled non-root service examples and
  design/operator notes. Preserved existing Pi workspace, connections and plugins.

Validation: `sh scripts/check.sh` passed 183 Rust tests, four Python adapter
tests, host/Wasm builds and lint checks; 38 Chromium tests passed. ARM64 release
build passed. On the attached Pi, the first integrated full refresh took
5.743 seconds (8.670 seconds including sleep/cleanup); the owner confirmed a
readable image. Source-driven output, two automatic clock updates, retained
restart cooldown and full recovery completed. The temporary clock was removed
and the original layout matched exactly. Both services were active and enabled.
Partial/fast refresh, physical quiet-hours and interrupted-power recovery, and
longer ghosting/maintenance runs remain pending; hardware stage 4 remains open.
The final two physical-state browser tests also passed after adding visible
cooldown/retry captions. The UX reviewer scored that requested fix resolved at
desktop, laptop and mobile sizes. Version remains `0.1.0`.

### Record potential screen improvements after hardware integration

- Added an owner-approved backlog for alternating components, combined feeds,
  pages with pinned information, scheduled views, relevance priority, and
  summary/detail views. Keep physical-display integration next; revisit the
  options after real-panel refresh and ghosting validation.
- Recorded presentation reliability considerations without promising unmeasured
  switching intervals or marking these features implemented.

Validation: planning-only change; local document links and whitespace checked.

### Allow internal overlap and fix design save warnings

- Allowed positioned items to overlap inside their parent component, following
  owner feedback. Kept whole-component separation, content boundaries, minimum
  item dimensions and the reserved data-status area. New items prefer clear
  space but can share the component when no clear rectangle remains.
- Corrected clipping detection: font line spacing alone no longer reports
  clipped text. Reports identify individual clipped items using rendered ink.
  A structurally valid reusable design can be saved or placed with a clear
  warning; genuine clipping remains visible and is not silently discarded.
- Made positioned Fit to contents enlarge clipped boxes without moving items
  or changing fonts, then fit the outer box. Refreshed precision fields after
  fitting so the inspector matches the preview.
- Made icon field selection prefer icon-key/icon-id instead of unrelated text,
  added an explanation for unavailable fields and the icon-name requirement,
  and used friendly field names and one-based item numbering in the designer.
- Isolated automated browser fixtures on a configurable test port so validation
  does not mutate an owner's active workspace. Updated overlap expectations and
  removed fixed-port assumptions from Google callback browser checks.

Validation: `sh scripts/check.sh` passed all 176 Rust tests and host/Wasm checks.
The isolated Chromium fixture passed all 36 tests, including new overlap/clipped
save/fit/icon-field regressions and the existing Google/source/device flows.
Frontend and embedded builds passed. Actual desktop/laptop reproductions were
captured without saved-state writes; the owner's preview workspace was retained.
A fresh source/screenshot reviewer inspected the owner's original image and five
new reproductions, returning SHIP for this desktop follow-up. No new detector
suppression was added. Version remains `0.1.0`; physical Pi/display and real
Google checks remain separate.

### Design reusable compact components before placement

- Added an independent component sandbox for every loaded plugin, existing
  connection and existing component. Start blank or customise a supplied
  template before needing display space. Compact starts use 14 px text, 4 px
  padding and 2 px gaps; Content/Position/Style reuse the approved owner UI.
- Added host-renderer content measurements and bounded compact fitting, with a
  wrapping penalty for awkward strips. Text sizes and all items are preserved;
  precise sizing and explicit free positioning remain available. Current-value
  feedback explains that future longer information may require room.
- Added named plugin-specific design storage alongside the workspace, atomic
  revision-checked save/delete APIs, plugin-relative bindings and source rebinding.
  Library save does not update the layout or completed screen. Failed placement,
  conflicts and failed storage retain the editable design; closing restores the
  previous layout draft and history. Personal design files are ignored by Git.
- Restored Delete for mouse-selected components/internal items with Undo and
  native text-field protection. Added a visible Design this component entry.
  Kept ordinary component resize handles and existing source/Google/device flows.
- Iterated independent UX reviews: repaired route/picker focus, laptop dock
  clipping, saved-design discovery, incomplete-name guidance and excessive
  wrapping. Retained the approved palette, typography, footer and incumbent
  DESIGN.md/token sidecar. Added design/operator documentation and actual local
  desktop/laptop captures.

Validation: `sh scripts/check.sh` passed all 173 Rust tests plus host and Wasm
checks. A clean sequential Chromium run passed all 34 tests (eight designer
workflows plus the existing 26); after the final saved-library refresh and field
label correction, the expanded save/close/rename test and affected weather/RSS
flow both passed again. Frontend type/build and embedded Rust build passed. Two
independent UX assessments rechecked their named fixes; a fresh finish reviewer
returned SHIP for the validated desktop scope after its stale-library and field
label fixes were scored resolved. Five final local captures show actual compiled
UI, with matching-values fit measurements and no browser page errors. Reviewed
functional grid/status-band detector advisories remain documented; no new global
suppressions were added. Pi, real Google account and physical display validation
remain pending. Version remains `0.1.0`; work is on `component-designer`.

### Redesign the owner workspace on UIUX

- Implemented the owner's chosen canvas/task-dock layout: compact navigation,
  large display preview, right inspector and component strip below. Content is
  editable before geometry and styling; conversion to free element positioning
  is explicit. Retained placement, bindings, templates and draft history; the
  owner-reported deletion/internal-designer regressions below remain open.
- Made Data sources a dedicated working page with a service chooser, separate
  demo/testing connectors, grouped plugin fields and forecast options. Google
  accounts have their own view, advanced app setup and prerequisite handling
  before calendar creation. A non-secret same-browser intent resumes calendar
  creation after successful linking.
- Moved quiet hours and advanced refresh policy into Device. Added semantic
  colours, larger readable controls, visible focus, human component names and
  narrower-width reflow. Retained focus through selection, numeric/Tab edits,
  movement and status updates; connection polling updates unchanged lists in place.
- Added recoverable initial loading and optional-metadata failures, plus named
  confirmations for saved connection deletion and account disconnection. Removed
  an unsupported unchanged-frame promise because removal can queue new pixels.
- Added the approved Odd Orbit logo and “Developed by Odd Orbit Software” footer,
  with Orbi on About only. Artwork is served locally from the Rust executable;
  the portrait loads lazily and both PNGs carry their supplied-artwork provenance.
- Recorded the implemented system in `DESIGN.md`, `.impeccable/design.json` and
  `docs/design/owner-workspace.md`; updated operator navigation and saved actual
  local screenshots. Kept the approved plan and earlier alternatives in
  `docs/planning`.
- Triaged the four completion-hook findings and recorded file-scoped detector
  exceptions in `.impeccable/config.json`: the dynamically populated frame image,
  hidden/centered canvas chrome and the owner's explicitly approved paper palette.
  No rules or files were globally disabled; application styling is unchanged.

Validation: frontend TypeScript/build passed; `sh scripts/check.sh` passed all
166 Rust tests and host/Wasm checks. A clean synthetic fixture passed all 26
Chromium tests, including six new UX regression tests. Both confirmation tests
passed again after the final copy correction. Independent finish review scored
its two material fixes resolved: secret-field construction and an element-editor
capture taken during redraw. Fifteen final screens were captured from the
compiled service without UI asset overrides; image loads, page errors, bounds,
documentation links and whitespace were checked. The local synthetic preview
remains available; no Pi, real Google account or physical panel validation was
performed. Version remains `0.1.0`.

Owner acceptance and merge: the owner approved the design for merging to `main`,
with two known issues scheduled alongside the next plugin-specific component
designer: Delete does not reliably remove mouse-highlighted components/elements,
and the internal designer is missing from their interactive workflow. Recorded
visible-entry, mouse-selection/deletion, text-input protection and undo criteria
in `docs/planning/delivery-plan.md`. The passing tests above do not cover these
reported paths; this merge does not claim either issue fixed. The UIUX work is
committed and merged locally; publishing to GitHub is separate.

### Review owner workflows and propose a UI redesign

- Recorded the confirmed everyday-owner audience, desktop priority, warm
  paper/green identity and separate advanced controls in `PRODUCT.md`.
- Completed two independent local reviews covering display editing, data
  sources, Google setup, display settings, keyboard behaviour and recovery.
  Recorded findings and implementation priorities in
  `docs/planning/ui-ux-review-2026-11-15.md`.
- Prepared three workspace directions and four supporting screen/branding
  proposals using synthetic data and approved Odd Orbit/Orbi references.
  Workspace structure and mascot placement await owner feedback.

Validation: inspected the synthetic local fixture in headless Chromium and
source; rendered seven static proposals at 1440 × 900 and checked loaded images,
document bounds and material clipping/state consistency. Review fixture and
reviewer overlay helper exited; the feedback comparison page remains available.
No application source, saved data, real Google setup or Pi state changed.
Runtime suites were not rerun for documentation/proposals. Version remains
`0.1.0`; no commit or push performed.

### Audit source before GitHub publication

- Reviewed Git-includable files and all 12 reachable commits for credentials,
  private runtime artifacts and known token/key patterns. Gitleaks findings were
  minified autocomplete/maxLength code, confirmed false positives rather than
  real secrets. One-way comparisons against three live Google credential values
  found no source/history matches; values were not returned to the session.
- Reviewed new and credential-related screenshots. Actual client/token files,
  local evidence and deployment archives remain outside ordinary Git adds.
  Recorded non-secret local address/path metadata and the audit's scope in
  `docs/usage/source-publication.md`.
- Added ignore rules for downloaded Google client JSON, private runtime files,
  environment files and common key formats, keeping example environment files
  and source fixtures available.

Validation: 12 private-path and five public-source/example ignore checks passed.
Redacted scanner reports and exact-match checks are retained under ignored local
artifacts. Documentation/whitespace checks passed. No runtime source changed;
version remains `0.1.0`. No commit or push was performed.

### First live Google link and setup follow-ups

- The owner enabled Calendar API for the OAuth project and completed a real
  login. A status-only Pi check confirmed one linked account, no linking error
  and no reauthorisation flag; no credential/token or calendar/event values were
  returned to the session.
- Recorded later work for linking UX and import of Google's Web application
  client JSON. Use synthetic fixtures during development and let the owner
  provide the real file directly to the Pi; keep private values out of logs,
  bundles, browser persistence and the public relay.
- Clarified credential-file guidance: Git ignore rules prevent ordinary source
  tracking but do not restrict assistant reads; an outside-checkout location
  reduces accidental inclusion, while access control requires enforced rules.

Validation: owner-confirmed real consent plus redacted Pi status passed.
Documentation links and `git diff --check` passed. No runtime code changed;
current desktop validation remains 166 Rust tests and 20 browser tests.
Multi-account fetches, refresh renewal and Calendar panel rendering remain
pending. Version remains `0.1.0`.

### Explain Google linking failures

- Retain a safe, in-memory failure code/message for known callback attempts and
  display guidance in the return banner and account setup form. Log only the
  fixed code; never reflect provider payloads or OAuth credentials. Clear the
  diagnostic on a new attempt/setup save and prevent replays from replacing it.
- Distinguish Google Calendar API disabled/missing-scope responses from client
  rejection, invalid grants, connectivity and other access failures. The former
  opaque callback did not retain the reported attempt's cause, so a new login
  is needed after this diagnostic update.
- Add provider-error redaction, legacy/modern disabled-API reasons, client
  rejection and diagnostic replay tests; extend browser callback assertions.

Validation: `sh scripts/check.sh` passed 166 Rust tests and host/Wasm checks;
editor build and all 20 Chromium tests passed. ARM64 release build and Pi update
passed, with layout, connections and Google configuration preserved. The new
service started in 50.10 seconds. The saved client was not rejected by a
deliberately invalid code probe, which does not establish Calendar API access.
A fresh owner attempt reported `calendar_api_disabled`, confirming Calendar API
access is disabled for the OAuth project despite the granted read permissions.
The owner must enable that API before consent completion and renewal can be
validated. Version remains `0.1.0`.

### Calendar setup on the Pi — 2026-11-15

- Verified the owner's deployed public callback returns `ok` over HTTPS. Added
  Caddy Docker Proxy label instructions to match the owner's Docker setup;
  no SSH access to the sensitive VPS was used.
- Built the current service for ARM64 and activated it with nine registered
  modules, including Calendar. Kept a private rollback backup, preserved layout
  revision 3 and connection configuration revision 2, and left the existing
  source process and physical panel alone. One observed service startup took
  50.67 seconds; this is not a new resource/performance baseline.
- Checked the Pi-hosted account setup form and Calendar selectors in Chromium.
  Client fields remained blank, the correct public callback was prefilled,
  linking stayed disabled before configuration, and discarding the connection
  form left saved state unchanged. Added a cropped setup screenshot containing
  no credentials.

Validation: ARM64 release build, staged archive checksum, service/API checks,
state preservation checks and Pi browser assertions passed with no page errors.
The previous full desktop check remains 164 Rust and 20 browser tests; this
update changes documentation only in the source checkout. Actual Google client
configuration, account consent, token renewal and Calendar panel rendering
remain pending. Version remains `0.1.0`.

### Google Calendar and hosted browser callback

- Added a read-only Calendar Wasm connector with bounded event windows, recurring
  instances, all-day/timezone handling, privacy filters and agenda templates.
  Derive a combined agenda from enabled calendar connections, preserving source
  labels, duplicate privacy and the oldest input's freshness.
- Added host-owned multi-account linking, private client/token storage, PKCE,
  one-use expiring state, renewal/rotation and reconnect handling. The account
  UI exposes calendar choices and never returns credentials. Calendar settings
  changes invalidate old cached text before another fetch.
- Added a stateless Node/Docker callback for
  `auth.paperphase.oddorbit.software`, with Compose/Caddy examples and owner-run
  deployment instructions. The browser returns to the editor's actual address;
  no fixed Pi hostname, VPS-to-Pi connection or port forwarding is required.
- Documented the protocol, multiple-Pi isolation, Cloud client setup, seven-day
  Testing expiry and bounded-pagination limitations. VPS deployment remains the
  owner's responsibility; no server access was performed.

Validation: `sh scripts/check.sh` passed all 164 Rust tests, formatting, host
and Wasm Clippy/build checks, including the compiled Calendar boundary test.
Editor build and all 20 Chromium tests passed, including cross-site callback
return, blocked cross-site API access and draft retention. Four relay tests,
Docker build, Compose validation and an isolated read-only container HTTP smoke
test passed. Documentation links and `git diff --check` passed. Live Google
consent/renewal, production callback deployment, new Pi resource checks and
physical Calendar rendering remain pending. Version remains `0.1.0`.

### Plan UI updates from GitHub releases

- Require web-UI updates for both the core application and installed plugins
  using GitHub releases, with version/release information and an explicit update
  action. Include this in release/distribution work rather than deferring core
  UI updates until after the initial release; retain SSH for recovery.
- Require a completed physical Updating message before stopping the service,
  retained through the accepted restart, followed by health checking and normal
  content restoration. Record independent activation/recovery ownership,
  compatibility/integrity checks, preserved state, interruption handling and
  rollback acceptance criteria.

Verification: documentation links and `git diff --check` passed. No updater is
implemented by this planning change. Version remains `0.1.0`.

### Plan component design before placement

- Recorded the agreed order: Google Calendar plugin, then a component designer
  that works before placement, then automatic physical-display integration.
- Require a blank or editable-template draft for every loaded plugin, with
  dimensions, bindings and presentation editable even when defaults overflow or
  no display space is available. Keep layout changes isolated until explicit,
  validated placement; retain the design after failed placement.
- Added acceptance criteria for oversized/overflowing defaults, crowded layouts,
  cancellation, plugins without templates and normal editing after insertion.

Verification: documentation links and `git diff --check` passed. This records
planned work only; no editor behaviour changed. Version remains `0.1.0`.

### First physical V2 full refresh

- Added a one-shot bring-up utility for the renderer's 800 × 480 binary PBM,
  using a separately supplied, pinned Waveshare V2 reference. It locks ownership,
  bounds BUSY waits and total operation time, records JSON evidence, requests
  sleep on success and releases HAT power/GPIOs on exit.
- Enabled SPI on the temporary Pi and displayed saved layout revision 3 on the
  attached monochrome V2 panel / Rev2.3 HAT. The full refresh took 5.74 seconds,
  with BUSY asserted then idle; sleep and cleanup completed. The owner visually
  confirmed a correct, readable image. Documented switches, SPI/GPIO mapping,
  reference revision, operating steps and the remaining integration work.
- Corrected the initial test wrapper's missing image data-mode transition;
  complemented bytes now pass through the vendor's D/C and chip-select handling.
  The first attempt timed out and released power. Its diagnostic report is kept
  alongside the successful retry and separate visual-confirmation evidence.

Validation: valid PBM dry run passed; truncated/wrong-resolution inputs were
rejected before GPIO import. A simulated SPI interface checked complete data-mode
planes, valid bytes, chip select, sleep and cleanup. The physical retry passed
and was visually confirmed. `git diff --check` passed; no Rust code changed.
The Rust service still uses its simulator; automatic physical updates, partial
refresh, maintenance and interrupted-update recovery remain pending. Version
remains `0.1.0`.

### Display revision identified

- Recorded the owner's inspected labels: Waveshare HAT revision 2.3 and
  monochrome 7.5-inch screen V2. The vendor documents 800 × 480, matching the
  simulator and replacing the earlier recalled 800 × 400 resolution.
- Selected `epd7in5_V2` as the initial vendor-driver reference while keeping
  current/older V2 selection, GPIO/SPI mapping, physical full/partial refresh
  and maintenance behaviour pending actual validation.

Verification: checked Waveshare's V2 specification and current driver constants;
documentation-only changes pass `git diff --check`. No display was driven.
Version remains `0.1.0`.

### First headless Zero 2 W validation

- Cross-built the current working tree as an ARM64 release application with its
  embedded frontend, then copied it and eight portable Wasm guests to a
  temporary 64-bit Trixie image. No physical display was attached.
- Ran all 31 runtime boundary tests natively, including compiled provider guests,
  infinite-loop interruption, memory limits, HTTP restrictions/timeouts and
  recovery. Passed 30 additional CLI/API assertions covering rendering, saves,
  conflicts, compiled fetching, private settings, quiet hours and restart/cache
  recovery. Six Chromium checks against the Pi's LAN editor covered browser
  editing, saving, reload persistence, completed preview/display equality and
  connector settings without JavaScript errors. Captured an actual screenshot;
  raw reports and artifact hashes remain in ignored local storage.
- Measured 1.94 s temperature-guest compilation and 4.99 ms median invocation
  latency over 100 runs. The eight-module service took 43.39 s to start and
  43.53 s to restart, with 51.2 MiB steady RSS, 52.5 MiB sampled peak RSS and no
  sampled process swap. Recorded this startup limitation and the workload's
  limits in the operator guide; these are initial measurements, not production
  resource budgets.
- Documented the temporary LAN test installation and the kernel-specific Wi-Fi
  workaround used to make the headless image reachable. Updated progress to
  distinguish native Pi evidence from pending Google-account and panel checks.

Validation: `sh scripts/check.sh` passed all 153 desktop Rust tests, formatting,
host/guest Clippy and eight Wasm builds. The frontend build passed. On the Pi,
all 31 native boundary tests and 30 CLI/API smoke assertions passed. Version
remains `0.1.0`; all six LAN browser checks also passed. Long-running workloads
and physical-display validation remain pending.

### Air quality, daily quotes and generic JSON

- Added three compiled plugins: Open-Meteo/CAMS AQI and pollen with hourly
  forecasts; online daily quotes with optional personal/alternating selection;
  and typed JSON Pointer mappings for public or privately authenticated APIs.
- Added editable template boards, units/model attribution, seasonal missing-data
  handling, valid-empty JSON states, strict type checks and optional observation
  timestamps. All reuse host networking, polling, caching and rendering.
- Added bounded row-based settings with text, multiline and choice cells for
  personal quotes and mappings, accessible row labels, isolated defaults and
  authoritative server validation. Optional secret headers remain redacted.
- Added fixed scheduler time and one bounded read of a connection's own previous
  primary dataset. Online quotes reuse persisted content for 24 hours without
  resetting source age; personal selection sends no quotes to the provider.
- Recorded the agreed plugin stretch and the later Leave in X minutes component,
  including calendar/transport dependencies, buffers and scheduled/stale states.
  Added design/usage documentation, provider notices and actual screenshots.

Validation: `sh scripts/check.sh` passed all 153 Rust tests, formatting,
host/guest Clippy and eight Wasm builds. TypeScript/frontend builds and all 18
Chromium flows passed, including row editing and exact preview/display equality.
Mermaid diagrams rendered; new screenshots were reviewed. Isolated live probes
verified Open-Meteo/CAMS and ZenQuotes, plus an unauthenticated local JSON source.
The restarted local service exposes all three plugins and preserves layout
revision 7 and existing connection settings, including private credentials.
Version remains `0.1.0`; Pi and physical-display validation are pending.

### Marked scheduled bus departures

- Show **Scheduled HH:MM** when a bus has no usable live estimate, including
  timetable trips absent from a successful real-time response. Live predictions
  retain priority for the same trip, service date and stop sequence.
- Import service IDs, weekday calendars, date exceptions and boarding types.
  Consider only the next three hours; handle overnight/DST service dates, and
  preserve cancellations, skipped calls and stop reassignments.
- Page selected-stop timetable references into bounded groups, build a per-run
  trip index and memoise metadata lookups. Existing templates display the marker;
  typed rows expose `status=scheduled` and `scheduled-at`, leaving live estimate
  and countdown fields null for timetable entries.
- Added native/compiled regression coverage and updated the canvas screenshot,
  design and usage documentation. The real archive with an empty live feed
  produced **44 · Enniskerry · Scheduled 23:45** for stop 2813.

Validation: `sh scripts/check.sh` passed all 138 Rust tests, formatting,
host/guest Clippy and five Wasm builds. TypeScript/frontend builds and the
Dublin Bus browser flow passed, including exact preview/display equality;
the updated screenshot was reviewed and Mermaid diagrams rendered. A replay
with the real public archive and no live updates verified calendar-based
fallback. The restarted local service preserved layout revision 7 and the key,
and returned **44 · Enniskerry · Scheduled 23:45** with `status=scheduled`, a
separate timetable timestamp and no live estimate/countdown value.
Version remains `0.1.0`; Pi and physical-display validation are pending.

### Dublin Bus and shared reference data

- Added a compiled Dublin Bus connector for up to eight numbered stops per
  connection, with private NTA-key settings, route filters, per-stop/combined
  templates and typed predictions. First requested stop: 2813, Ranelagh Road.
- Use one compact NTA protobuf feed for all selected stops. Decode borrowed
  slices, bound candidates, preserve cancellation/skipped/unavailable states,
  handle valid trips without IDs and avoid invented scheduled/destination data.
  Join signed delays to selected-stop timetables, propagate sparse updates
  forward with NO_DATA/SKIPPED semantics, and handle service dates, overnight
  times and Dublin daylight-saving boundaries.
- Added explicit secret-header grants, bounded larger work profiles and generic
  immutable reference lookups using the existing HTTP pool. Ordinary connector
  budgets remain unchanged; keys are absent from URLs and public settings reads.
- Added enabled-only conditional ZIP/CSV imports, byte-range extraction, CRC and
  size checks, grouped selected-stop streaming, durable last-good tables,
  shared memory admission, automatic
  refresh/retry and preparation status. Generic multiline settings support stop
  lists without removing their text/byte limits.
- Added synthetic fixtures, host/guest/browser coverage, design/operator docs
  and attribution. NTA's token policy requires 60-second spacing; a private-key
  probe returned a 763,765-byte protobuf feed on 2026-11-11.

Validation: `sh scripts/check.sh` passed all 134 Rust tests, formatting,
host/guest Clippy and five Wasm builds. TypeScript/frontend builds and all 15
Chromium flows passed; the bus flow was rechecked after the final guest fix.
Mermaid diagrams rendered and both new screenshots were reviewed. Two
quota-spaced captures exercised real protobuf feeds and streamed public schedules
without committing private keys or live captures. The replay exposed sparse
delay propagation and inconsistent descriptor-route separators; exact trip joins
now resolve route/headsign data while known conflicting routes remain unavailable.
One desktop replay used about 113 million fuel, 10.6 MB guest memory and 37 ms;
the explicit bus grant is 500 million fuel, leaving default budgets unchanged.
The backed-up local service retained layout revision 7, all settings and the key.
Its live 2813 board returned route 44 to Enniskerry, an arrival estimate, explicit
unavailable-time content and matching observation times across all three datasets.
Version remains `0.1.0`; Pi and physical-display validation are pending.

### Luas departures

- Added a Rust/Wasm Luas connector using one shared-host HTTPS request for both
  directions, service messages and provider observation time. Includes the 67-stop
  selector, direction/destination filtering, bounded XML parsing, sorted arrival
  rows, due/unknown/empty states, attribution and two editable board templates.
- Charlemont with both directions is the first requested live connection.
  Defaults are 60-second polling/shared-origin spacing and 120-second staleness;
  no published numeric provider quota was found, so that remains unconfirmed.
- Added optional observation timestamps for additional datasets, persisted by
  the host, so fresh fetches of old transport data remain stale consistently.
  Increased bounded setting choices to 128 and made shared-origin scheduling
  fair when multiple connections request every available slot.
- Added deterministic parser/DST tests, compiled guest and cache integration,
  browser coverage, operator/design documentation and third-party data notice.
  Air quality remains planned after the user's transport-priority change.

Validation: the complete Rust script passed all 117 tests, formatting,
host/guest Clippy and four Wasm builds. TypeScript/frontend builds and all 14
Chromium flows passed; the Luas flow was rechecked while capturing its completed
display frame. Mermaid diagrams rendered and actual screenshots were reviewed.
The local service was backed up/restarted with its saved layout unchanged.
Charlemont's first live connection returned fresh data for both directions,
six retained arrivals and matching observation times in both datasets. Version
remains `0.1.0`; Pi and physical-display validation remain pending.

### Plugin-owned weather icons

- Added static monochrome Meteocons artwork, MIT notice, pinned provenance and
  offline atlas generation under `plugins/weather/assets`. No weather artwork
  is embedded in the main binary.
- Added bounded generic PNG sprite-pack loading, semantic literal/data-bound
  icon elements, nearest-neighbour drawing, clipping, freshness scheduling and
  missing-asset warnings. Registered manifests load at startup.
- Weather now publishes 33 semantic keys across current/hourly/daily datasets,
  using provider day/night flags for current/hourly clear/cloud variants.
  New templates contain icons; existing saved layouts and symbols remain valid.
- Added icon pack/selection/size controls to the internal editor and documented
  custom sprite-sheet replacement, mappings and third-party attribution.

Validation: the complete Rust script passed 108 tests, formatting, host/guest
Clippy and three Wasm builds. TypeScript/frontend builds and all 13 Chromium
flows passed, including icon editing and exact preview/display equality. Mermaid
diagrams rendered and the actual icon editor screenshot was reviewed. The local
service loaded all 33 keys and five sizes after a backed-up restart, preserving
the saved layout revision and connection settings. Existing weather cooldowns
remain in force; cached data gains icon fields on its next successful fetch. Pi
and physical-display checks remain pending. Version stays `0.1.0`.

### Plugin setup diagnostics

- Diagnosed components without data when the service starts without registered
  modules and with a clock pinned by `--now`; settings/templates alone cannot
  execute a plugin.
- Added explicit unloaded-plugin status, disabled Fetch actions with setup
  instructions, template hints, and a fixed-clock warning. Exposed clock mode
  in workspace status and documented the correct live startup command.
- Preserved the existing workspace and connection settings when restarting the
  local service with registered modules and the real clock. Verified successful
  weather and RSS fetches from the user's existing connections.

Validation: the full Rust script passed all 103 tests, formatting, host/guest
Clippy and guest builds. TypeScript/frontend builds and all 13 Chromium flows
passed, including unloaded-plugin/fixed-clock guidance. The running local
service reported both real connections ready and all saved components fresh,
with the same saved layout revision. Version remains `0.1.0`.

### Weather forecasts and RSS plugins

- Added Rust/Wasm Open-Meteo weather with current, hourly and daily datasets,
  local-time forecast labels, metric/imperial display temperatures, condition
  symbols, and hourly rain-window summaries including showers. Air quality is
  agreed as the next separate plugin.
- Added bounded UTF-8 RSS 2.0/Atom parsing, plain-text headlines, namespace/base
  handling, safe links, duplicate filtering, successful empty feeds, and durable
  RSS TTL polling hints. Article pages and images are never requested.
- Added finite decimal/HTTP URL settings, validated connection templates, editable
  component names, per-connection source grants, and shared origin spacing.
  Extended the experimental SDK with atomic multi-dataset publications,
  observation timestamps, and lower-bound polling hints while preserving the
  legacy single-dataset host call.
- Persist all datasets together, mark retained data stale together, preserve
  cooldowns and original-origin hints across configuration changes, and enforce
  aggregate cache/publication budgets. Added operator/design documentation and
  actual UI screenshots. UI package installation remains pending.

Validation: the complete Rust script passed on x86-64 Linux with 103 tests,
formatting, host/guest Clippy and all three guest builds. TypeScript/frontend
builds and all 12 Chromium flows passed. The compiled weather guest handled a
48-hour fixture within the unchanged fuel budget; Mermaid diagrams rendered and
actual UI screenshots were reviewed. A live Open-Meteo fetch through the compiled
guest returned fresh current data, 24 upcoming hourly periods and three daily
forecasts on 2026-11-11. RSS publisher-specific live validation, Pi measurements,
Google accounts, and physical display validation remain separate. Version stays
`0.1.0`.

### Simulated refresh controller

- Added component refresh requests and a saved, validated refresh policy.
  Host-owned synthetic capabilities, alignment, and hard maintenance limits
  decide partial/full mode independently of component requests.
- Compare completed and desired packed pixels, align dirty bounds outward,
  include moved/removed content, skip unchanged frames, and promote updates for
  baseline recovery, count, age, area, or explicit full requests.
- Batch queued frames, serialize active operations, enforce monotonic minimum
  intervals/backoff, and preserve the exact completed revision when newer work
  arrives. Quiet hours prevent new starts while active operations finish.
- Retain completed pixels after failure, retry with a full refresh, and wake
  waiting work when saved intervals change. Added UI mode/reason reporting,
  policy controls, design/operator documentation, and browser coverage.
- Updated delivery order to build initial real-source plugins in the simulator
  before physical hardware. Weather/RSS are the default next candidates.

Validation: the complete Rust check script passed on x86-64 Linux with 89 tests,
formatting, host/guest Clippy, and the compiled guest build. TypeScript and
frontend builds passed; all 11 Chromium flows passed, including policy promotion,
persistence, unchanged manual refresh, and error/recovery status presentation.
Updated Mermaid diagrams rendered successfully and the UI screenshot was reviewed.
Synthetic profile values do not establish physical panel capabilities or safe
maintenance settings. Pi, Google account, and physical display validation remain
pending. Version stays `0.1.0`.

### Internal element editor

- Added optional positioned text/data/clock boxes, with vertical flow retained
  for existing layouts. Rust validates minimum size, bounds, and non-overlap
  inside padding and the reserved host data-status strip.
- Added renderer-measured flow conversion, a cropped component canvas, element
  selection, drag/resize, numeric and keyboard placement, adding/removing
  elements, and flow restoration through the existing history and save paths.
- Preserved explicit font sizes and clipped each element independently. Outer
  resizing and source/padding changes reject arrangements that would cut off
  positioned contents. Added design/operator guidance and an actual screenshot.

Validation: the complete Rust check script passed on x86-64 Linux with 79 tests,
host/guest formatting and Clippy, and the compiled guest build. TypeScript and
frontend builds passed; all nine Chromium flows passed, including measured
conversion pixel equality, collision recovery, internal history, persistence,
hidden-content feedback, and status-strip protection. Pi performance, Google
accounts, and physical display validation remain pending. Version stays `0.1.0`.

### Compiled plugin foundation

- Created the Paperphase Rust workspace, CLI, experimental guest SDK, and a Rust
  temperature example compiled to portable WebAssembly.
- Added Wasmtime/Cranelift preparation with fresh invocation state, shared host
  HTTP networking, explicit origin grants, and strict typed-dataset validation.
- Enforced guest memory, stack, table, fuel, request, response, and publication
  limits. Applied fuel before module startup, disabled redirects/proxies/retries,
  and retained published data only after a successful invocation.
- Added a deterministic local API demo and JSON reports separating runtime
  setup, compilation, invocation, guest memory, and whole-process RSS measurements.
- Added 18 boundary tests, host/guest formatting and lint checks, a check script,
  a locked dependency graph, and GitHub Actions validation.
- Documented the implemented ABI, data structures, execution flow, limits,
  development commands, initial desktop measurements, and outstanding hardware
  and account-linking validation. Added the project README and identity.

Validation recorded: all 18 boundary tests passed in an isolated x86-64 Linux
container, including the compiled Rust guest; formatting, host/guest Clippy,
release builds, and a ten-invocation release demo passed. A Ranelagh Luas HTTPS
forecast response was parsed successfully. Pi measurements, Google OAuth,
provider polling allowances, and physical display validation remain pending.

### Development workflow

- Use short, descriptive commit subjects and keep detailed change descriptions
  in this file.
- Keep the version at `0.1.0` during the current experimental foundation work.
  After the earliest stable stage, increment the minor version on every commit
  and update the workspace package entries in `Cargo.lock` accordingly.

### CI and build outputs

- Include the GitHub Actions workflow that installs the Rust guest target and
  runs the complete host/guest check script on pushes and pull requests.
- Ignore Cargo build output, local caches, compiled native Wasm caches, and
  profiling output so generated files stay out of source commits.

### Shared model and display simulator

- Extracted datasets and validation into `paperphase-core`, independent of
  Wasmtime. Added typed dataset publication to the Rust guest SDK and updated
  the temperature example without changing the experimental host-call ABI.
- Added versioned layouts, stable component/block identities, account-scoped
  data bindings, validation error paths, and bounded geometry/content checks.
- Added snapshot freshness using fetch and optional observation times, source
  errors, stale-content indicators, and distinct missing/empty-data states.
- Added a shared monochrome renderer with a licensed bundled DejaVu font,
  clipped text, wrapping/ellipsis, fixed font sizes, alignment, bounded glyph
  caching, and a packed one-bit framebuffer.
- Added PNG previews and PBM exports from the same pixels, plus change bounds
  covering moved and removed content. Added `paperphase simulate` and sample
  layouts/datasets, implementation diagrams, a generated frame, and usage docs.
- Added model, renderer, and CLI tests, including a compiled-plugin-to-renderer
  workflow. The browser editor, service, scheduling, persistence, and hardware
  validation remain pending; this is still experimental version `0.1.0`.

Validation: `sh scripts/check.sh` passed on x86-64 Linux: formatting, host/guest
Clippy, compiled guest build, and all 40 tests (18 boundary, 7 model, 10 renderer,
5 CLI). Checked every decoded PNG pixel against packed frame data, exercised
input/output alias protection, visually inspected the generated sample frame,
and verified the bundled font checksum and documentation links. Pi and physical
display measurements remain pending.

### Desktop editor and simulated service

- Added `paperphase serve`, embedding a compiled TypeScript frontend in the Rust
  executable, with loopback/LAN binding, host addresses, and simulator status.
- Added separate displayed/draft views, text/data templates, native-pixel drag
  and resize, optional grid/snapping, numeric placement, keyboard controls,
  collision feedback, last-valid-position recovery, undo/redo, and Save/Discard.
- Added a block builder with typed dataset/row bindings, text, number formatting,
  spacing, borders, fixed-size fonts, alignment, and overflow controls. Draft
  previews use the existing Rust renderer; no browser text rasterisation is used.
- Added atomic workspace persistence, exclusive process ownership, revision
  conflicts that retain drafts, and separate saved/completed simulator revisions.
  Kept render work bounded and off async workers; commit work survives a client
  disconnect. Added origin/host checks and request-size limits for the LAN API.
- Added service integration tests and desktop Chromium workflows, embedded-asset
  consistency and browser checks in CI, an actual editor screenshot, and design
  and operator documentation. Version remains experimental `0.1.0`.
- Replaced a bare semicolon in the editor sequence diagram's response label;
  Mermaid treats it as a statement separator rather than message text. Reproduced
  the original error and verified both design sequence diagrams with Mermaid 11.

Validation: frontend type checking/build, `sh scripts/check.sh` (43 Rust tests),
and desktop Chromium workflows passed on x86-64 Linux. Verified preview isolation,
matching preview/completed PNG bytes, failed writes, competing saves, restart
persistence, pointer interactions, bindings, Save/Discard, and retained drafts.
Pi resource measurements, Google account linking, live scheduling, and physical
display validation remain pending. This is the first editor slice, not completion
of delivery stage 2.

### Built-in clock and simulated refresh scheduling

- Added host-rendered time/date sources with IANA timezones, 12/24-hour time,
  English long/short/ISO/weekday dates, and a two-block Time & date template.
  Added per-block clock controls using the host's timezone catalog.
- Added minute/local-date and bound-snapshot freshness deadlines, skipped missed
  ticks, backward-clock handling, unchanged-frame suppression, and a frame ID
  separate from layout revisions so browsers receive clock-only pixel changes.
- Added optional timezone-aware quiet hours to atomic workspace saves, including
  settings Undo/Redo and Discard. Paused updates retain completed pixels and
  render the newest saved content when quiet hours end. Older workspaces load
  with quiet hours disabled.
- Added Refresh display through the same gate, pending/error/paused status, and
  completion checks that prevent old or newly quiet/outdated frames from being
  published. Added clock/refresh design notes, diagrams, usage instructions, and
  actual screenshots. Direct positioning inside components remains later work.

Validation: `sh scripts/check.sh` passed with 54 Rust tests, including calendar/
DST boundaries, missed ticks, backward adjustments, quiet pause/resume, competing
completions, unchanged pixels, old workspace compatibility, and settings
persistence. Frontend type checking/build and all four desktop Chromium workflows
passed. Both updated Mermaid diagrams rendered to SVG in Chromium. The compiled
temperature guest is 89,886 bytes (previously 89,882). Version remains `0.1.0`; Pi measurements,
provider scheduling, Google linking, and physical refresh validation remain pending.

### Connector settings and connection records

- Added bounded, typed connector definitions for text, integers, booleans,
  choices, and write-only secrets, with defaults, required values, UTF-8 limits,
  polling bounds, and field-specific errors that do not quote submitted values.
- Added generated Connections forms with independent Save/Discard/Delete,
  retained forms after conflicts, secret presence/replace/clear controls, and
  keyboard handling that preserves an underlying layout draft.
- Added a separate revisioned connection store with atomic persistence,
  owner-only Unix file permissions, restart validation, and no secret values
  returned by the API. Omitted secrets retain their saved value; explicit null
  clears an optional secret. Secrets are plaintext in the private runtime file.
- Added a labelled settings-only demonstration catalog and optional
  `--connector-definitions` input. This slice does not execute connectors, fetch
  provider data, or install plugins. Added design/usage notes and an actual UI
  screenshot; the public plugin/SDK contract remains experimental.

Validation: `sh scripts/check.sh` passed with 61 Rust tests, including definition/
value bounds, secret handling, old-workspace coexistence, restart persistence,
custom descriptors, competing saves, failed writes, and layout independence.
Frontend type checking/build and all six Chromium workflows passed, including
generated fields, secret placeholders, discard/clear, independent conflicts, and
retained layout drafts. Version remains `0.1.0`; compiled connector integration,
provider scheduling, Pi measurements, Google linking, and physical display
validation remain pending.

### Compiled connector fetching and polling

- Added local portable-Wasm registrations with explicit source-origin grants,
  one shared runtime/HTTP client, one active guest, and one bounded HTTP attempt
  per service invocation. Added a bounded `settings_json` host call and SDK
  settings reader; extended the Rust example with location/units and empty data.
- Connected saved records to automatic polling and Fetch now with persisted
  attempt deadlines, shared-origin floors, exponential backoff, and HTTP
  Retry-After hints that survive invocation failure and normal service restart.
- Persisted latest account-scoped datasets and retained stale last-good content
  after failures. Kept successful empty results distinct. Added cache/file bounds,
  generation checks for late results, and storage recovery that prevents new
  requests until pending retry metadata is durable.
- Added a data epoch separate from layout/config revisions, invalidated obsolete
  frames, refreshed browser dataset choices, and preserved drafts during data
  updates. Fetching continues during quiet hours while completed pixels remain
  held. Added per-connection status and eligibility controls.
- Added the Rust `demo-source` command, an example registration, compiled-source
  browser coverage, implementation/usage documentation, and an actual screenshot.

Validation: `sh scripts/check.sh` passed with 74 Rust tests, including the compiled
Rust guest through service polling, quiet hours, empty/error cases, durable caches,
restart cooldowns, settings edits/recreation, cache limits, and obsolete frames.
Frontend type checking/build and all seven Chromium workflows passed, including
Fetch now → dataset binding → Save → matching preview/completed PNGs. Mermaid
diagrams rendered in Chromium; the Rust demo source returned its documented JSON
and stopped cleanly. The updated example Wasm is 145,407 bytes. Version remains
`0.1.0`; real provider/account rules, UI installation, final plugin contracts,
historical storage, Pi budgets, and physical refresh validation remain pending.
