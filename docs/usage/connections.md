# Configure connections

Open **Data sources** in the [desktop editor](desktop-editor.md). Choose **Add data source**.
For a demonstration, expand **Advanced: demo & test connectors**. **Demo weather settings** lets you save a form.
The **Temperature connector** can [fetch a sample reading](compiled-connectors.md).

1. Choose a service and name the connection.
2. Choose whether to enable the source. Enter its polling interval in seconds. The source minimum also applies to **Fetch now**.
3. Complete the source fields. To try the demo, enter a value in **Test secret**. This demo makes no API requests.
4. Choose **Save connection**. To change it later, select **Configure** beside its name.
5. To remove a connection and its private settings, select **Delete connection**. Check the name before confirming.

When a saved form opens, secret fields appear empty. **Saved · leave blank to keep** means the server already holds a value.
Leave the field blank to keep it. Enter a replacement to change it. Select **Clear** to remove an optional secret.
Required secrets must keep a value. The editor and API do not return saved secret values.

**Discard form** reloads current records and removes local edits. Close/Escape
preserves a dirty form until Save or Discard. A competing save retains your form
and disables Save until you discard it. Connection changes do not affect an
unsaved layout draft retained on the Display page. Ctrl/Cmd+S saves the active connection
form. Canvas shortcuts resume after returning to Display.

## Custom definitions

Copy and edit the example descriptor catalog, then start with:

```sh
cargo run --locked -p paperphase -- serve \
  --connector-definitions /path/to/connector-definitions.json
```

This replaces the bundled catalog. It supplies form definitions only and does
not load an executable plugin. Follow the example's schema version and typed
input structure. See the [settings design](../design/connector-settings.md).
Definitions must continue to describe saved records. An unknown connector,
incompatible changed field, or invalid saved value stops startup with an error.
Restore the previous definitions or a backup rather than deleting state blindly.

Use `--connector-bindings` to register modules and explicit source origins for
definitions that should fetch. See [compiled connector operations](compiled-connectors.md).
For signed packages, use the [plugin manager](release-updates.md#install-or-uninstall-a-plugin).
The settings schema and guest SDK remain experimental.

## Files and backup

With the default workspace, records are stored in
`.paperphase/workspace.connections.json`, created on first save. A custom
`--state-file` uses the same path with its extension replaced by `connections.json`.
The connection store has its own configuration revision and is protected by the
workspace's process lock. Registered connectors also persist their latest data
and rate-limit metadata in this file, without advancing that configuration revision.

Secrets are stored as plaintext in this owner-readable file, not encrypted.
Stop Paperphase before backing up/restoring it alongside the workspace and any
custom definitions/snapshots. Preserve restrictive file permissions and treat
backups as private. Do not commit these runtime files to Git. On Unix, application
saves create files with no group/other permission bits.

Run `sh scripts/check.sh` for Rust validation and `pnpm --dir web test` after
rebuilding the frontend/executable for browser checks. Setting
`CAPTURE_SCREENSHOTS=1` also updates `docs/design/images/connection-settings.png`.
These desktop connection tests use sample values. Real accounts, live providers and Pi hardware require separate checks.

Google account setup has a separate view under **Google accounts**. Selecting
Google Calendar without a linked account opens the prerequisite setup before
creating a connection draft. After successful linking in the same browser, that
calendar-creation intent resumes. Save or discard any layout draft before leaving
for Google. Disconnecting an account requires a named confirmation.
