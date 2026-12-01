# Develop for Paperphase

Paperphase runs a Rust host on the Pi. The browser edits layouts and source settings through the host's HTTP API. The same renderer supplies preview pixels and screen output. The supervisor runs as a separate process and manages signed software updates.

![A plugin publishes data to the host. The host renders a frame for the editor and display.](../site/data-flow.svg)

| Part | Responsibility |
| --- | --- |
| Connector definition | Declares the connector ID, settings, polling limits and optional component templates. The editor generates forms from this definition. |
| Connection | Holds one owner's settings and fetch schedule for a connector. Two weather locations are two connections. |
| Wasm guest | Reads its connection settings and publishes typed datasets through the SDK. It can use the network access granted by the host. |
| Host | Validates definitions and output. It handles secrets, HTTP requests, caching, scheduling, persistence and GPIO access. |
| Renderer | Resolves layout bindings against snapshots. It draws the preview and prepares pixels for the physical screen. |
| Supervisor | Verifies signatures, selects release slots, checks the host after restart and restores the previous state if activation fails. |

## From a field to a screen

A dataset has an ID, a field schema and rows. A layout binding identifies a connection, dataset, field and row. For example, a weather component can use row zero of its current conditions. Keep IDs stable across compatible releases. Owners can change text size and placement without changing the plugin.

A template supplies a starting layout for a connector. The editor replaces the template connection with the selected source. Owners can also create a design in the editor and reuse it across connections of the same type.

Fetching and rendering have separate schedules. A failed fetch can leave the last good snapshot available with a stale indication. Saving a layout changes the desired frame. The host records the displayed frame after the driver acknowledges it. Quiet hours and display timing can delay the physical update.

## Find the implementation

| Repository path | Contents |
| --- | --- |
| `crates/paperphase-core` | Shared types for datasets, layouts, connectors and validation. |
| `crates/paperphase-plugin-sdk` | Rust functions that call the guest ABI. |
| `crates/paperphase-runtime` | Wasm execution, limits and host imports. |
| `crates/paperphase-render` | Layout measurement, fonts, drawing and frame output. |
| `crates/paperphase/src/server` | Editor API, source fetching, scheduling and storage. |
| `crates/paperphase/src/update` | Signed packages, install inventory, activation and recovery. |
| `plugins/` and `examples/temperature-plugin/` | Working guests, fixture data and provider examples. |
| `web/src/` and `web/tests/` | Browser editor and Playwright acceptance tests. |

When a template is empty, check the source snapshot first. Then check the dataset ID, field ID and row. If the preview is correct but the physical display differs, inspect the acknowledged frame and refresh status.

## Develop locally

Install the Rust toolchain from the repository CI configuration. Use the same compiler and guest target as the tagged release.

```sh
git clone --branch RELEASE_TAG https://github.com/Odd-Orbit-Software/Paperphase.git
cd Paperphase
rustup toolchain install 1.96.0 --component rustfmt,clippy --target wasm32-unknown-unknown
rustup override set 1.96.0
cargo build --locked -p paperphase
target/debug/paperphase serve --listen 127.0.0.1:8080
```

Open the editor at `http://127.0.0.1:8080`. Use a separate state directory for each experiment. The default simulator does not access the GPIO pins.

Run `sh scripts/check.sh` to check Rust, release tools and compiled guests. It requires the Wasm target and loopback networking. To test the browser, install the pnpm version in `web/package.json`, run `pnpm --dir web install --frozen-lockfile`, then build the editor. Rebuild the host after changing the embedded assets. Install Playwright Chromium and run `pnpm --dir web test`.

## Build the handbooks

Install Python 3.12 or later and MkDocs 1.6.1 in a virtual environment. From the repository root, build a preview into an empty directory.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install mkdocs==1.6.1
.venv-docs/bin/python scripts/build-docs.py --preview RELEASE_TAG --output /tmp/paperphase-handbook
.venv-docs/bin/python -m http.server 8000 --bind 127.0.0.1 --directory /tmp/paperphase-handbook
```

Open `http://127.0.0.1:8000`. The navigation file is `docs/site/mkdocs.yml`. Place operator procedures under `docs/usage` and developer guides under `docs/design`. The build copies only the listed guides and their illustrations.

A successful host release starts **Publish versioned handbooks**. The workflow rebuilds each published handbook from its Git tag. The site root selects the newest stable release. **Versions** links to earlier handbooks. Plugin-only releases leave the host handbook versions intact.

## Contracts and compatibility

The host version, guest ABI and plugin version are separate. This release uses `paperphase_v0`. Distribute portable Wasm. Keep compiled native caches on the device that creates them. A plugin update must preserve the approved connector definition and access contract. Design for empty responses, invalid settings, timeouts and longer text.

[Runtime ABI and limits](https://github.com/Odd-Orbit-Software/Paperphase/blob/RELEASE_TAG/docs/design/plugin-foundation.md) · [Settings schema](https://github.com/Odd-Orbit-Software/Paperphase/blob/RELEASE_TAG/docs/design/connector-settings.md) · [Build a standalone plugin](create-plugin.md)
