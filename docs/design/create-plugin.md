# Build a standalone message plugin

This tutorial creates an offline Rust plugin in its own repository. It publishes one text field. The owner selects the message in the source settings and can place the field on the display.

## Create the project

Use the [development setup](developer-guide.md#develop-locally). Keep the tagged Paperphase checkout and the new repository in the same parent directory. Stop any previous simulator on port 8080.

```sh
# Start in the directory that contains the Paperphase checkout.
mkdir -p message-plugin/src
cd message-plugin
git init
rustup override set 1.96.0
```

Create **Cargo.toml**.

```toml
[package]
name = "message-plugin"
version = "1.0.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
paperphase-plugin-sdk = { path = "../Paperphase/crates/paperphase-plugin-sdk" }
serde_json = "1"
```

The relative path uses the sibling SDK checkout. Pin that checkout to the same release in CI. Commit the generated Cargo.lock for reproducible plugin builds.

Create **src/lib.rs**.

```rust
use paperphase_plugin_sdk::{Dataset, Field, FieldKind, publish_dataset, settings};

#[unsafe(no_mangle)]
pub extern "C" fn run() -> i32 {
    let Ok(values) = settings() else { return 1 };
    let message = values.get("message").and_then(|v| v.as_str()).unwrap_or("Hello");
    let dataset = Dataset {
        schema_version: 1,
        id: "board".into(),
        fields: vec![Field { id: "message".into(), kind: FieldKind::Text, unit: None }],
        rows: vec![[("message".into(), serde_json::json!(message))].into()],
    };
    i32::from(publish_dataset(&dataset).is_err())
}
```

The host calls `run` for each fetch. Return zero after a successful publication. An empty successful dataset uses an empty row list. Return an error if the guest cannot produce valid data.

## Define the settings and template

Create **plugin.json**. Choose your own permanent connector ID before public distribution.

```json
{
  "definition": {
    "id": "workshop.message", "name": "Message board",
    "description": "Display a message from this Pi.",
    "min_poll_secs": 60, "default_poll_secs": 300,
    "settings": [
      {"id":"message","label":"Message","input":{"type":"text","max_bytes":128,"default":"Hello"}}
    ],
    "templates": [{
      "id": "message", "name": "Message card",
      "component": {
        "id":"card", "rect":{"x":0,"y":0,"width":200,"height":80},
        "padding":8, "gap":4, "border":true,
        "blocks":[{
          "id":"line", "font_size":20, "align":"left", "overflow":"wrap",
          "source":{"kind":"field","binding":{
            "connection_id":"template","dataset_id":"board","field_id":"message","row":0
          }}
        }]
      }
    }]
  },
  "source_url": null
}
```

The field ID and dataset ID match the values published by the guest. The connector needs no network access. For a network plugin, declare its fixed HTTPS source in the contract. Use the SDK and the host's HTTP grant to request data.

## Build and register locally

Run these commands from `message-plugin`. The two JSON files are local simulator inputs. The catalog retains the built-in definitions for the sample workspace.

```sh
cargo build --release --target wasm32-unknown-unknown
python3 - <<'PY'
import json
from pathlib import Path
definition = json.loads(Path("plugin.json").read_text())["definition"]
catalog = json.loads(Path("../Paperphase/examples/simulator/connectors.json").read_text())
catalog["connectors"].append(definition)
Path("definitions.json").write_text(json.dumps(catalog))
registration = {
    "connector_id": definition["id"], "offline": True, "stale_after_secs": 3600,
    "wasm": "target/wasm32-unknown-unknown/release/message_plugin.wasm"
}
Path("bindings.json").write_text(json.dumps({"schema_version": 1, "bindings": [registration]}))
PY
mkdir -p state
../Paperphase/target/debug/paperphase serve --listen 127.0.0.1:8080 \
  --state-file state/workspace.json --connector-definitions definitions.json \
  --connector-bindings bindings.json
```

1. Open `http://127.0.0.1:8080`. Choose **Data sources → Add data source → Message board**.
2. Enter a connection name and a message. Enable the source. Save and wait for a successful fetch.
3. Open **Display → Edit layout → Add component**. Choose **Message card** for that connection.
4. Save the layout. Check that the message appears in **On display**.
5. Change the message and save the connection. Wait for the next eligible fetch. Check the new message and test the longest allowed value.

Keep the private `state/` directory, `target/` and signing keys outside source control. For distribution, [sign the plugin and publish its catalog](publish-plugin.md).
