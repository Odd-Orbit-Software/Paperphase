# Put a QR code on the display

1. Open **Data sources → Add data source → QR code**. Name the source so
   you can find it when adding a component.
2. Choose **Web address**, **Plain text**, **Wi-Fi network**, **Email address**,
   **Phone number** or **SMS number**. For Wi-Fi, enter the SSID, choose the
   security type and fill in the password if needed. Anyone who scans this
   code or a copy of the preview can read the encoded credentials.
3. Enable and save the connection. When the source shows **Last fetched**, open
   **Display → Edit layout → Add component** and select **Scannable QR code**
   from that source. Preview it, then choose **Save to display**.
4. Scan the result with your phone. The component starts with a 160 px square.
   If a longer payload is difficult to scan, increase **QR size (px)** and make
   room for it in the layout. Keep other elements outside the white margin.

To change the destination, edit and save the same data source. Components using
that connection pick up the regenerated code. Web addresses must include
`http://` or `https://`. Text supports up to 512 UTF-8 bytes.

## Host and plugin installation

The QR drawing block requires a host built with QR support. Existing foundation.7
installs predate the change. To use it from a checkout, build with
`sh scripts/check.sh` and start the host with
`--connector-bindings plugins/bindings.example.json` from the repository root.
This registration file references the workspace’s built guest modules.

For an existing custom Pi installation, add the `qr.code` entry from
[the example bindings](../../plugins/bindings.example.json) to the installation’s
bindings file and set its Wasm path to the installed QR module. The bootstrap
module path is `plugins/qr.code/plugin.wasm`. The entry grants offline execution.
Keep existing connector entries. A managed installation also needs a plugin
target in its supervisor inventory to receive independent QR package updates.
See the [installation and update guide](release-updates.md).

### Install QR from the editor

On foundation.11 with the upgraded supervisor, open **Device → Plugins → Add
plugin**, include experimental releases and install **QR code** from the
official catalog. After the restart choose **Add data source**. The
[plugin manager and supervisor guide](release-updates.md#install-or-uninstall-a-plugin)
covers removal, reinstall and the one-time supervisor upgrade.

### Register QR manually on older managed installations

1. Install **Paperphase foundation.8** in **Device → Updates** first. Wait for
   the supervisor to report that the application is healthy.
2. From the foundation.8 GitHub release, download the bootstrap archive and
   `SHA256SUMS` to an empty directory on the Pi. Check the archive and extract
   just the QR guest. The example uses the existing test installation path.

   ```sh
   archive=paperphase-bootstrap-aarch64-unknown-linux-gnu.tar.gz
   grep -F "  $archive" SHA256SUMS | sha256sum --check
   tar -xzf "$archive" paperphase/plugins/qr.code/plugin.wasm
   install -D -m 0644 paperphase/plugins/qr.code/plugin.wasm \
     /home/pmck/paperphase-test/plugins/qr.code/plugin.wasm
   ```

3. With the updater idle, stop `paperphase.service` and back up
   `live/bindings.json` and `installation.json`. Append this object to the
   existing `bindings` array in `live/bindings.json`:

   ```json
   {
     "connector_id": "qr.code",
     "wasm": "/home/pmck/paperphase-test/plugins/qr.code/plugin.wasm",
     "offline": true,
     "work_budget": { "response_bytes": 65536, "fuel": 300000000 },
     "stale_after_secs": 604800
   }
   ```

4. In `installation.json`, copy an existing plugin entry in `targets` to a
   new key named `qr.code`. Keep its `repository`, `trusted_keys` and
   `target.abi`. Set `label` to `QR code`, `target.connector_id` to
   `qr.code`, and `baseline` to the absolute Wasm path above. Start
   `paperphase.service`. The plugin should now appear under **Data sources**.
5. Under **Device → Updates**, check for experimental releases and install
   **plugin-qr.code-v0.1.0** for the QR target. The updater verifies the signed
   package. Future QR plugin releases use this same target.
