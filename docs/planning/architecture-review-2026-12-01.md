# Architecture and code quality review · 1 December 2026

**Repair the supervisor’s path handling and rollback sequence first.** The setup script can reject a working plugin or record the wrong module. A failed restore can also leave the live data directory missing. Both affect recovery on an unattended Pi.

The review followed data from the Wasm guests through the Rust host, renderer and browser. It also covered the Python installation and packaging tools, update supervisor and Google callback service. The baseline was foundation.13. The findings below identify the evidence for each behavior and a test for a future fix.

## Correctness and recovery

### High · Host and supervisor resolve the same module path differently

The host resolves a relative Wasm path against the bindings file’s parent. The supervisor configuration script resolves it against the service working directory. Existing configuration tests use an absolute module path.

**Reproduced locally.** Place `module.wasm` beside `live/bindings.json` and set `wasm` to `module.wasm`. With the installation root as the working directory, the configuration script reported “Installed module is missing”. Adding a different file of the same name at the root made the script record that file as the baseline.

**Fix and test.** Resolve relative paths against the bindings file in both places. Test absolute paths, a nested bindings file and two same-named modules. Existing operators can use an absolute module path as a workaround. [Host loader](../../crates/paperphase/src/server/fetching.rs) · [Configuration script](../../scripts/configure-updates.py) · [Current tests](../../scripts/tests/test_update_configuration.py)

### High · Rollback moves live state before it finishes preparing the replacement

In `restore`, the supervisor copies the backup to a staging directory. It moves the live directory aside, then calls `preserve_display_cooldown` on the staged copy. Journal parsing, writing or syncing can still fail at that point. On that error path, the former live data survives in a private sibling directory, but its configured path is absent.

**Evidence.** Source inspection of the operation order. No power interruption or storage failure was induced on hardware.

**Fix and test.** Validate and sync the staged journal before moving the live directory. Handle failure of the final rename and interruption between renames. Inject failures at both boundaries. On retry, require one complete directory at the configured path and preserve the cooldown and recovery backup. [Restore and recovery](../../crates/paperphase/src/update/agent.rs)

### High · An all-day event can appear twice and on the wrong date

The Calendar guest converts a date-only event to midnight in the connection’s time zone. The combined agenda identifies an occurrence by UID and timestamp. It then formats the timestamp in each destination connection’s time zone.

**Reproduced locally.** An isolated Rust harness called the actual guest converter and host agenda function. Two connections saw the same synthetic event on 1 December 2026, one in Dublin and one in New York. The Dublin agenda printed two entries for 1 December. New York printed one for 30 November and one for 1 December.

**Fix and test.** Preserve the calendar date and exclusive end date through publication. For an all-day occurrence, group by UID and calendar date. Continue using instants for timed meetings. Cover mixed zones, daylight-saving boundaries, recurring events, existing cached snapshots and the existing title-privacy rule. [Guest conversion](../../plugins/google-calendar/src/lib.rs) · [Combined agenda](../../crates/paperphase/src/server/agenda.rs)

### Medium · Update all can miss a higher version on a later release page

Discovery reads 20 GitHub releases at a time. Once it finds any matching release for a target, it stops searching for that target. Version sorting then has only the first matching page. A lower version published more recently can hide a higher version on a later page. The dropdown can omit it too.

**Evidence.** Source trace through `discover`, `sort_for_display` and `batch::latest`. The current bound is ten pages. This finding concerns a higher version *inside* that bound.

**Fix and test.** Keep collecting matching releases within the existing work limit. Define what the UI says if the search reaches that limit. Test a newly published patch for an older branch on page one and a higher compatible version on page two. Preserve draft, channel, target and opaque-tag rules. [Release discovery](../../crates/paperphase/src/update/releases.rs) · [Batch selection](../../crates/paperphase/src/server/updates/batch.rs)

### Medium · The plugin catalog can misreport a lookup failure as an empty channel

The catalog reports an overall failure if all targets fail. If only some targets fail, it drops their error messages. Their rows carry an empty release tag, which the editor labels “No release on this channel”. An owner might change channels when the actual remedy is to retry the lookup.

**Fix and test.** Preserve per-target errors through the catalog response. Use a fixture with one valid release, one failed lookup and one genuinely empty channel. Verify three distinct outcomes and keep installation available for the successful target. [Catalog discovery](../../crates/paperphase/src/server/updates/plugins.rs) · [Plugin rows](../../web/src/plugins.ts)

## Performance and maintenance

| Priority | Evidence and consequence | Improvement and check |
| --- | --- | --- |
| Medium | Every open editor polls `/api/state` once per second. The host builds a JSON value containing the complete saved layout while holding the workspace lock. In a three-component fixture, 2,006 of 2,996 response-body bytes described the layout. The idle browser also clones the returned layout. | Return a small status response for ordinary polls. Fetch layout content on a revision change. Measure bytes and latency with two open tabs and a large layout. Check that drafts, conflict detection and restart recovery still work. [State endpoint](../../crates/paperphase/src/server.rs) · [Browser polling](../../web/src/app.ts) |
| Medium | Each managed update can retain a package, release slot and private-data backup. Repeated plugin releases accumulate these files on the SD card. The operator guide already records the absence of automatic cleanup. | Track retained bytes before starting a batch. Define retention around the active job, installed slots and last usable rollback point. Test a small disk and interrupted cleanup before making deletion automatic. [Supervisor](../../crates/paperphase/src/update/agent.rs) · [Operator guide](../usage/release-updates.md) |
| Low | `official_binding` parses the embedded bindings JSON on every call. Catalog discovery calls it for each official definition and while checking reserved names. | Parse once and index by connector ID. Preserve the temperature example and error behavior. Measure catalog construction apart from GitHub latency. [Binding lookup](../../crates/paperphase/src/update/plugins.rs) · [Catalog loop](../../crates/paperphase/src/server/updates/plugins.rs) |
| Low | Two Rust writers independently implement temporary-file creation, sync, rename and parent-directory sync. They differ in newline handling and their 1 MiB boundary. A change to one writer can leave different crash behavior in the other. | Share the atomic write operation after serialization. Keep size and formatting policy at each call site. Test the exact boundary and distinguish a failed rename from a directory-sync failure after commit. [Workspace writer](../../crates/paperphase/src/server.rs) · [Update record writer](../../crates/paperphase/src/update/store.rs) |
| Medium | The browser’s main module owns layout drafts, device navigation, polling, keyboard handling and source forms. Device starts an edit by clicking the layout button. A global Delete handler also acts while a picker owns focus. The UI review reproduced both problems. | Give each editing surface explicit ownership of commands and draft transitions. Move one behavior at a time, starting with Discard and Delete. Keep the existing API and add the cross-screen tests from the [UI review](ui-review-2026-12-01.md). [Browser entry point](../../web/src/app.ts) |

## Boundaries worth keeping

The core layout and renderer already work without a browser or physical panel. The separate supervisor can restore saved state across an app restart. Guests request network access through the host, and the callback service can handle account linking without storing calendar events. Keep those boundaries when fixing the specific problems above.

The two local reproductions used temporary data. The review did not use private accounts, change a live Pi or perform hardware fault injection. Pi SD-card timing, power-loss behavior and long-running resource measurements need their own checks.
