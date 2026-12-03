# UI updates from GitHub releases

The `release-updates` branch followed rotation commit `5145b19`. The [requirements](requirements.md) and [delivery plan](delivery-plan.md) record the agreed scope.
The repository had no published releases at the first check. On 21 November 2026, foundation.1 shipped 24 audited assets from `2f92ef7`.
The foundation.2 release from `e734554` centered the update notice at the owner's request.

Desktop and isolated Pi uploaded-package activation/rollback passed. The regular
managed service restored owner revision 5. Real Pi discovery now finds the first
published releases only after experimental opt-in. Real GitHub app and weather
plugin activation passed through the UI, with backups, acknowledged Updating,
healthy restart and final restoration of owner revision 5. The owner confirmed
the centered message and correct weather display. Both release-commit branch/tag
checks passed. Version remains `0.1.0`. See the design validation ledger.

## Delivery contract

- Device → Updates is the ordinary owner flow: check, review release/version,
  explicitly update, see progress, reconnect. Application and installed plugins
  use the same flow. Package upload and a GitHub release URL remain available.
  The owner confirmed normal releases by default and experimental releases opt-in.
- Use signed portable packages with explicit kind, publisher/repository, release
  tag, build identity, platform/ABI/schema compatibility and complete file hashes.
  Verify publisher signature, GitHub asset digest when supplied, byte limits,
  file paths and payload hashes before preparing activation. GitHub HTTPS and a
  downloaded checksum alone are not a publisher-signature check.
- A small independent update agent owns activation and recovery. Its immutable
  executable is outside the app release slot, so a failed replacement cannot
  remove its own rollback process. A supervised application child can restart
  without granting the LAN app arbitrary service-control commands.
- Persist a transaction record before side effects. Download the entire package and verify it.
  Use the serialized display worker to show and acknowledge the Updating notice. Pause writes and back up private state.
  Select the prepared release atomically. Start the app and check its health before resuming normal output. Respect physical cooldowns throughout.
- Preserve layouts, named designs, Google/connection credentials, snapshots and
  provider-rate metadata. Initial packages retain schema/ABI 1. Incompatible
  migrations are rejected rather than guessed. Rollback restores the previous
  release and its compatible private state. Interrupted activation is recovered
  by the agent at startup. Failed rollback stays visible and has an SSH path.
- Installed plugin updates keep host-owned origin/auth/reference grants. They
  replace portable Wasm and declared assets, never publisher-provided native
  caches. Plugin identities and host ABI must match the installed target.

## Package and installation direction

Use a bounded signed JSON envelope followed by a gzip stream of ordered regular
file payloads. The signed manifest names every file, exact size and SHA-256.
No archive extraction, symlinks, scripts or arbitrary lifecycle hooks are needed.
Ed25519 verification uses the existing ring dependency. Publisher private keys
stay outside source/images. Installations retain only trusted public keys.

The update agent supervises the app and watches a private filesystem queue.
Immutable releases and plugin slots live separately from the private data
folder. Application health requires the expected launch transaction and a
successfully initialized editor/runtime. Normal panel output is held until the
agent approves health. Agent/bootstrap upgrades retain a documented SSH path.

## Validation

Test malformed or altered packages, wrong architectures and ABIs, download limits, invalid paths, and signature or hash failures.
Test concurrent requests, closing the browser, failed startup, interrupted activation and rollback.
Verify private-state retention, quiet-hours restoration, acknowledgement of the Updating notice and restart on a real panel.
Desktop mock releases, uploaded packages, real GitHub discovery, Pi execution
and human optical checks must be reported separately.

## UI direction

Operate mode. Ordinary extension of DESIGN.md. Preserve existing paper/green
surfaces, native controls, Device navigation and separate advanced settings.
Lead with installed software, available release and the next clear action.
Progress names the current action. Failures identify outcome and recovery.
Use actual screenshots and a fresh Impeccable finish reviewer before completion.

## Direction contract

THESIS: the owner can identify installed software, review a selected release and
understand the restart/recovery outcome before and after starting an update.

OWN-WORLD: inherit DESIGN.md's paper/green surfaces, native controls and quiet
flat rows. This extends Device and introduces no replacement visual world.

STORY: check releases, review version/notes, explicitly confirm, verify download,
acknowledge Updating, restart and health-check, then resume or recover.

FIRST VIEWPORT: show installed Paperphase and Check for updates immediately.
Show the current update outcome/progress above software rows. Starting from a
lower plugin reveals/focuses progress once, without moving the page on each poll.
Keep unrelated layout-editing status out of this view.

FORM: existing Device subsection navigation and a flat software list. Keep
experimental releases, direct URLs and package upload in Advanced. Stack
controls on narrow screens. Desktop remains the editing priority.

FINISH: unreviewed and undocumented is unfinished. This build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Independent plugin versions

The owner selected independent plugin versioning as the next work after
`v0.1.0-foundation.3`. Each connector needs its own version and tag. Publishing
one connector should offer an update only for installations with that connector.
Core release tags should continue to supply a complete bootstrap for a new Pi.
Existing signed foundation packages, publisher trust and explicit selection of
older releases must keep working. Test a mixed installation with the app and
plugins on different releases before publishing a real plugin update.

Implemented with crate-owned versions, connector-specific signed releases and
paged discovery. Local release fixtures exercised a 0.2.1 weather package and
a 0.1.0 app bootstrap. A managed-process test checks a 0.2.1 plugin install and
the host's independent version. No production plugin has been bumped for this
change.
