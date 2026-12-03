# Update Paperphase and plugins

1. Save or discard layout changes in each open editor tab.
2. Open **Device → Updates**. For foundation builds, enable experimental releases under **Advanced update options**.
3. Choose **Check for updates**. Select a release and read its notes.
4. Choose **Update**. Confirm **Update and restart** to begin installation.

From foundation.4, **Device → Updates → Update all** checks every registered
plugin and the application on your selected release channel. Enable experimental
releases to include foundation builds. Save your draft in each open editor tab,
then confirm once. You can close the browser and reopen Updates to see progress.
Each plugin restarts and passes its health check before the next update begins.
The application goes last. If an update fails, earlier successful updates stay
installed. Review the error and run Update all again after resolving it.

Paperphase downloads the selected package, verifies the trusted publisher,
platform/ABI and all files, then shows **Updating Paperphase** on the e-paper.
It waits for acknowledgement before stopping. The supervisor backs up private
state, activates the release, restarts and health-checks the app. This page
follows read-only supervisor progress while the main app restarts. Keep power
connected. On the partial-refresh V2 profile, the Updating notice and restored content skip the automatic refresh timer. An active transfer, recovery delay or startup health check can still delay the transition.

Explicit updates may show their notice during quiet hours. Normal content after
health approval follows your saved quiet-hours and display policy. Layouts,
connections, Google credentials, reusable designs, cached data and provider-rate
state are preserved. Updating a plugin keeps the host's source/auth/reference
grants and does not reset its polling cooldown. Failed verification leaves the
installed version untouched. Failed startup triggers rollback with compatible
saved data. If rollback fails, use the recovery steps below.

Advanced controls also accept a specific release page from the configured GitHub
repository, or a downloaded signed `.ppkg` file. Select the matching installed
software first. Packages cannot run arbitrary install scripts, change host
permissions or import a publisher's native Wasm cache. This first updater keeps
state schema 1, updater protocol 1 and `paperphase_v0`. Incompatible migrations
are rejected. Native Linux GNU aarch64 and x86_64 builds require a compatible
loader. The capability preflight rejects an executable that cannot run here.

## Install or uninstall a plugin

Open **Device → Plugins → Add plugin**. Choose an official release or enter the
public GitHub repository that publishes the plugin. Enable **Include experimental
releases** for foundation-era QR releases. Review the release, requested access
and publisher. For an external repository, compare the SHA-256 fingerprint with
one obtained separately from the publisher, then enter it to confirm. Install,
wait for the healthy restart and return to **Plugins → Add data source**.

**Uninstall** lists affected sources, layout components and saved designs.
Confirm to remove the runtime binding and updater target. Saved source settings
(including secrets) and placements stay on the Pi. **Update all** skips removed
plugins. Choose **Reinstall** to browse the original repository and restore
access to those sources.

### Upgrade an existing supervisor for 1.0.0

Install **1.0.0** through **Device → Updates**. Wait for the update to finish and reload the editor.
To read the HTML recovery guide while the editor is offline, upgrade the supervisor over SSH.
Run these commands **on the Pi** while the updater is idle.
Set `install_dir` to the directory that contains your `installation.json`. The example uses `/opt/paperphase`.
To find that directory, run `systemctl cat paperphase.service` and read the `--installation` argument.
Fresh installations from the 1.0.0 bootstrap already include this supervisor.

```sh
set -eu
install_dir=/opt/paperphase
work=$(mktemp -d)
cd "$work"
release=https://github.com/Odd-Orbit-Software/Paperphase/releases/download/v0.1.0-1.0.0
archive=paperphase-bootstrap-aarch64-unknown-linux-gnu.tar.gz
curl -fL --retry 3 -O "$release/$archive"
curl -fL --retry 3 -O "$release/SHA256SUMS"
grep -F "  $archive" SHA256SUMS | sha256sum --check
tar -xzf "$archive" paperphase/bootstrap/paperphase-update-agent
agent="$install_dir/bootstrap/paperphase-update-agent"
sudo install -m 0755 paperphase/bootstrap/paperphase-update-agent "$agent.v1-new"
sudo cp -p --no-clobber "$agent" "$agent.before-v1"
sudo systemctl stop paperphase.service
sudo mv -f "$agent.v1-new" "$agent"
sudo systemctl start paperphase.service
systemctl is-active paperphase.service
```

Open **Device → Plugins** again. If the new supervisor fails to start, restore the previous executable before changing any plugin registrations.

1. Stop `paperphase.service`.
2. Run `sudo cp -p "$agent.before-v1" "$agent"` in the same shell.
3. Start `paperphase.service`.

After a registration change, use a supervisor that understands the plugin registry.

## One-time setup for existing development images

Factory images should include this setup. Existing manually deployed images
need the supervisor installed once through SSH. This is an operator step. Normal
owners then use the UI. The examples use the `paperphase` service account and `/opt/paperphase` on the Pi.
Use your actual account and installation path in the unit and configuration. Existing installations can keep their directory names.

Build both native binaries and the portable plugins using the documented host
and cross-compilation setup. The supervisor executable lives in a bootstrap
folder outside writable app release slots. Keep it there across core updates.
The config contains only trusted **public** signing keys, target identities,
paths and serve arguments. Do not copy publisher private keys to an image.

1. Create private `bootstrap/` and `managed/` directories under the installation root.
2. Place the application at `bin/paperphase` and the supervisor at `bootstrap/paperphase-update-agent`. Keep the existing `live/` data.
3. Check each Wasm path in the bindings file. Relative paths start at the directory containing the file.
   Absolute module paths also work. See the [earlier path-resolution review](../planning/architecture-review-2026-12-01.md).
4. Run the command from the source checkout. Replace the example paths with your installation paths.

```sh
python3 scripts/configure-updates.py \
  --output /opt/paperphase/installation.json \
  --root /opt/paperphase/managed \
  --data-dir /opt/paperphase/live \
  --application /opt/paperphase/bin/paperphase \
  --working-dir /opt/paperphase \
  --platform aarch64-unknown-linux-gnu \
  --bindings /opt/paperphase/live/bindings.json \
  --health-url http://127.0.0.1:8080/api/update-health \
  --status-port 8082 \
  -- serve --listen 0.0.0.0:8080 --state-file live/workspace.json \
  --connector-bindings live/bindings.json --display waveshare-v2-partial \
  --waveshare-vendor-dir /opt/paperphase/panel
```

The script uses the repository's public publisher keys by default and refuses
to overwrite an existing config or put managed releases inside the data backup.
Custom repositories require explicit `--publisher KEY_ID=BASE64_PUBLIC_KEY`.
It inventories installed modules without copying source credentials or changing
host grants/private state. Review the generated configuration before installing
[the managed service](../../deploy/paperphase-managed.service) as
`/etc/systemd/system/paperphase.service`. Stop the old service before replacing
its binary/unit, keep its binary/unit backup, reload systemd and start the new
service. Preserve the existing physical journal's cooldown throughout.

Atomic data-folder rollback needs write access to the data folder's parent.
The managed unit therefore permits the installation parent and marks bootstrap,
baseline binaries, vendor files and config read-only within it. Keep these nested
protections when adapting paths. Allowing only `live/` prevents atomic directory
replacement. This follows systemd's [path namespace controls](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html#ReadWritePaths=).

Port 8082 is read-only supervisor progress. It has no activation/configuration
API and returns no credentials or private paths. Browser reads are restricted
to the same hostname and configured app port. The main editor permits this
specific status origin in its CSP. Set `status_port` to 0 to disable it. Browser
progress then waits for the main app to reconnect. Keep normal LAN access rules.

The supervisor's health check expects `/api/update-health` on loopback and the
new child's launch identity. It waits up to 180 seconds with a short stable
ready period. Normal output stays held until health approval. The independent
supervisor is not replaced by a core UI update. Bootstrap upgrades retain the
SSH path.

## SSH status and recovery

Run these commands on the Pi. Substitute the absolute installation path from your active service unit wherever the example uses `/opt/paperphase`.

```sh
/opt/paperphase/bootstrap/paperphase-update-agent status \
  --installation /opt/paperphase/installation.json
```

If automatic rollback reports **Recovery needed**, stop the service. Run recovery, then restart the service only if recovery succeeds.

```sh
sudo systemctl stop paperphase.service &&
/opt/paperphase/bootstrap/paperphase-update-agent recover \
  --installation /opt/paperphase/installation.json &&
sudo systemctl start paperphase.service
```

Run recovery with the supervisor stopped. It restores the completed backup and previous release.
It preserves the panel cooldown and retains failed-version data in a separate private folder.
If the backup or previous executable is missing, keep the files in place. Use your known-good bootstrap executable, service unit and private-state backup.
Keep the transaction backup until recovery finishes. An interrupted backup leaves the original data in place.

### Review storage before removing old updates

On Linux, Update all checks free space for the downloads, a private-data backup
for each target and one rollback copy. Extracted slots and filesystem overhead
can require more space. The reported requirement is a lower bound.

To inspect old updates, stop the managed service and run the installed supervisor
as its service account. Set `INSTALLATION` to the absolute path of the installation
JSON file used in the service unit. Use the supervisor executable from that unit.

```sh
paperphase-update-agent prune --installation "$INSTALLATION"
```

The preview lists eligible paths and their sizes in bytes. Run the same command
with `--apply` to remove those artifacts. Start the managed service again when
you finish. Cleanup requires a healthy current transaction with a complete
rollback backup. It keeps the installed slots, the current rollback point,
transaction records and failed jobs. Older successful jobs can have their
packages, obsolete slots and private backups removed. If cleanup stops partway
through, run the preview again before applying the remaining changes.

## Publish a Pi update with GitHub Actions

Push an annotated host version tag for a reviewed commit on main. The tag must match the workspace version. Its annotation supplies the update notes. The Pi release workflow runs the checks, builds the ARM64 binaries, signs the packages and publishes the release. A stable host tag uses the form `v1.0.0`. Foundation tags remain experimental. The Pages workflow builds the handbook after publication.

### Release one plugin

1. Change the plugin's `[package].version` in its own `Cargo.toml`. Keep the
   application and other plugins at their existing versions. From the workspace
   root run `cargo check -p <plugin-crate>` to refresh `Cargo.lock`, validate
   the change and merge the reviewed commit to `main`.
2. Tag that commit with `plugin-<connector-id>-v<version>`. For a weather update
   whose crate version is **0.1.1**, the maintainer would run:

   ```sh
   git tag -a plugin-weather.open-meteo-v0.1.1 -m "Describe the weather change here."
   git push origin refs/tags/plugin-weather.open-meteo-v0.1.1
   ```

3. The workflow checks that the tag matches the plugin's declared version and
   publishes one signed plugin package, its public manifest, `BUILD.json` and
   `SHA256SUMS`. Owners select the individual plugin under **Device → Updates**.
   During the foundation stage both app and plugin releases require experimental
   opt-in. A release URL or a local signed package also works on older installations.

A failed publish job can resume its draft. Use a new version tag for changed
plugin contents. Foundation.1 through foundation.3 remain valid sources for the
original bundled update packages.

### Signing environment

The GitHub environment `pi-release` allows three **tag** rules: `v*.*.*` for
stable host releases, `v0.1.0-foundation.*` and `plugin-*-v*`. Add each one with
the ref type set to **Tag**. A branch rule with the same pattern does not match
tags, and the publish job then fails with "not allowed to deploy to pi-release
due to environment protection rules". To fix that, correct the rule and re-run
the failed jobs. Give release tag creation rights to trusted maintainers.
Its environment secret `PAPERPHASE_PUBLISHER_KEY_B64` contains the base64-encoded
PKCS#8 key for `paperphase-release-1`. To provision the environment secret from
a trusted machine with an authenticated GitHub CLI, stream the existing key
directly into the CLI:

```sh
base64 -w0 /private/path/paperphase-release-1.pk8 |
  gh secret set PAPERPHASE_PUBLISHER_KEY_B64 --env pi-release --repo Odd-Orbit-Software/Paperphase
```

The packager checks the public half against `deploy/publisher-keys.json`.
Keep a private backup of the original publisher key. The VPS OAuth client
and broker signing key are separate deployment credentials.

## Manual package creation

The repository provides `deploy/publisher-keys.json`. It contains public keys
only. Publisher private keys stay outside source and images. Keep your signing key in a private location outside the repository. Back it up before replacing the build machine.
Distribute the public key with the installation.

To create a separate publisher key at an explicit private path:

```sh
paperphase-update-agent keygen --private-key /private/path/publisher.pk8
```

The command prints only its public key. Keep the key identifier/public value in
the installation trust configuration. `public-key --private-key PATH` prints
that public value again. Private `.pk8` files and `.ppkg` build artifacts are
ignored by Git. The package builder includes only declared payloads/notices.

Create signed packages using a **native** signing tool, even when packaging an
ARM application built on another architecture:

```sh
python3 scripts/package-release.py \
  --agent target/release/paperphase-update-agent \
  --private-key /private/path/publisher.pk8 --key-id paperphase-release-1 \
  --release v0.1.0-foundation.1 --build SOURCE_COMMIT \
  --output .paperphase/release-candidate \
  --platform aarch64-unknown-linux-gnu \
  --application target/aarch64-unknown-linux-gnu/release/paperphase \
  --plugin weather.open-meteo=target/wasm32-unknown-unknown/release/paperphase_weather_plugin.wasm \
  --icons weather.open-meteo=plugins/weather/assets
```

Add `--plugin CONNECTOR=MODULE` for each other compiled plugin. Include the
matching architecture's bootstrap supervisor separately for one-time installs.
The script writes `.ppkg`, public manifest sidecars and `SHA256SUMS`, and refuses
to overwrite an existing release asset. Upload the packages to the matching
GitHub release. Discovery expects `paperphase-<Rust-target>.ppkg` for the core
and `<connector-id>.ppkg` for each plugin. Do not upload private keys, configs,
backups, live data or local Wasm native caches.

Foundation package/application version remains `0.1.0`. Release tags/build IDs
distinguish experimental builds. Mark foundation releases as pre-releases so
normal owners must opt in. Publishing is a separate explicit maintainer action.
No release is created just by checking, uploading a local package, or committing.
GitHub asset SHA-256 adds transfer integrity. The Ed25519 publisher signature is
checked separately against installed public keys. See the
[GitHub release asset API](https://docs.github.com/en/rest/releases/assets).

## Validation status

Desktop package/process/browser checks, real GitHub discovery, uploaded-package
activation, Pi execution and optical checks are separate evidence. Current
results are recorded in [the update design](../design/release-updates.md) and
`changelog.md`. Unperformed checks must not be inferred from a working simulator.

## Publish a third-party plugin catalog

Publish `paperphase-plugins.json` at the root of your GitHub repository's default
branch. Use the same repository spelling in the signed package. An index can
list multiple plugins under one Ed25519 public key. For example:

```json
{
  "schema_version": 1,
  "key_id": "example-release",
  "public_key": "BASE64_RAW_ED25519_PUBLIC_KEY",
  "plugins": [{
    "definition": {
      "id": "example.message", "name": "Message", "description": "A local message",
      "min_poll_secs": 60, "default_poll_secs": 3600, "settings": []
    },
    "source_url": null
  }]
}
```

Save the matching entry from `plugins` as `plugin.json`. Set `source_url`
to a fixed HTTPS endpoint if the guest needs network access. The connector
definition uses the existing settings and component template schema. Use the
packager with `--repository OWNER/REPO --plugin example.message=plugin.wasm
--contract example.message=plugin.json` and your own signing key. Publish the
resulting `example.message.ppkg` on a GitHub release, preferably tagged
`plugin-example.message-v1.0.0`. Publish the SHA-256 fingerprint of the
**decoded public key bytes** through an independent channel. The Pi checks the
signed contract on install and every update. Preserve the approved contract
and signing key when publishing compatible upgrades.
