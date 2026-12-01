# Publish and maintain a plugin

Complete the [standalone example](create-plugin.md). Use a public GitHub repository for the catalog. The package and catalog must use the same repository name, connector definition and publisher key.

## Create a publisher identity

From the plugin repository, build the signing tool for your development computer. Keep the private key in a private directory outside the repository. Generate it once for this publisher.

```sh
cargo build --locked --manifest-path ../Paperphase/Cargo.toml -p paperphase --bin paperphase-update-agent
agent=../Paperphase/target/debug/paperphase-update-agent
keydir="$HOME/.local/share/paperphase-publisher"
install -d -m 0700 "$keydir"
key="$keydir/publisher.pk8"
test ! -e "$key" && "$agent" keygen --private-key "$key"
public=$("$agent" public-key --private-key "$key")
printf '%s' "$public" | base64 --decode | sha256sum
```

Back up the key privately. Give owners the SHA-256 fingerprint through an independent channel. The fingerprint uses decoded public key bytes.

## Publish the catalog and package

Run the following commands in the same shell. Replace `OWNER/REPOSITORY` with your repository. Keep the connector ID consistent with `plugin.json`.

```sh
repository=OWNER/REPOSITORY
tag=plugin-workshop.message-v1.0.0
python3 - "$public" <<'PY'
import json, sys
from pathlib import Path
contract = json.loads(Path("plugin.json").read_text())
catalog = {"schema_version": 1, "key_id": "message-publisher",
           "public_key": sys.argv[1], "plugins": [contract]}
Path("paperphase-plugins.json").write_text(json.dumps(catalog, indent=2) + "\n")
PY
```

Commit the catalog at the root of your default branch. Commit your source, contract and Cargo.lock. Push that commit to GitHub. From that exact revision, build and sign the package.

```sh
cargo build --locked --release --target wasm32-unknown-unknown
python3 ../Paperphase/scripts/package-release.py \
  --agent "$agent" --private-key "$key" --key-id message-publisher \
  --repository "$repository" --release "$tag" --build "$(git rev-parse HEAD)" \
  --plugin workshop.message=target/wasm32-unknown-unknown/release/message_plugin.wasm \
  --contract workshop.message=plugin.json --output dist
cp ../Paperphase/LICENCE.md dist/Paperphase-LICENCE.md
git tag -a "$tag" -m 'First message plugin release'
git push origin "$tag"
gh release create "$tag" --repo "$repository" --verify-tag \
  --title 'Message board 1.0.0' --notes 'First offline message board.' \
  dist/workshop.message.ppkg
```

The packager refuses to overwrite an existing package. For another version, use a new output directory. Review any third-party terms before distribution. The Paperphase SDK carries its own licence and required notice. Include applicable licence and attribution files with your distribution.

## Verify the owner workflow

Use a managed test installation. Open **Device → Plugins → Add plugin**. Enter the repository, check its access request and enter the independently obtained fingerprint. Install the plugin. Configure a source and place its template. Uninstall it, then reinstall it and check the saved settings.

For a compatible update, keep the same connector ID, access contract and signing key. Increment the plugin version and publish a new tag and matching package. Test **Device → Updates** with a previously installed version. A prerelease appears only when the owner enables experimental releases.

[Package and catalog reference](https://github.com/Odd-Orbit-Software/Paperphase/blob/RELEASE_TAG/docs/usage/release-updates.md#publish-a-third-party-plugin-catalog) · [First-party licence](https://github.com/Odd-Orbit-Software/Paperphase/blob/RELEASE_TAG/LICENCE.md)
