#!/usr/bin/env python3
"""Assemble a Pi release from the tagged binaries, guests and public repository files."""
import argparse
import gzip
import hashlib
import io
import json
import re
import shutil
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLATFORM = 'aarch64-unknown-linux-gnu'
KEY_ID = 'paperphase-release-1'
# Connector IDs are part of the update protocol. Folder names are build inputs.
PLUGINS = {
    'example.temperature': 'examples/temperature-plugin',
    'weather.open-meteo': 'plugins/weather',
    'rss.headlines': 'plugins/rss',
    'transport.luas': 'plugins/luas',
    'transport.dublin-bus': 'plugins/dublin-bus',
    'environment.air-quality': 'plugins/air-quality',
    'daily.quote': 'plugins/daily-quote',
    'qr.code': 'plugins/qr-code',
    'generic.json': 'plugins/generic-json',
    'calendar.google': 'plugins/google-calendar',
}


def cargo_package(directory):
    return tomllib.loads((directory / 'Cargo.toml').read_text())['package']


def release_plugin(tag, app_version, plugins):
    if tag == f'v{app_version}' or re.fullmatch(r'v' + re.escape(app_version) + r'-foundation\.[1-9][0-9]*', tag):
        return None
    for connector, metadata in plugins.items():
        version = metadata['version']
        if tag == f'plugin-{connector}-v{version}':
            return connector
    sys.exit('Expected a matching host version, foundation tag or plugin-<connector-id>-v<plugin Cargo version>')


def check_arm_binary(binary):
    with binary.open('rb') as handle:
        header = handle.read(20)
    if header[:6] != b'\x7fELF\x02\x01' or header[18:20] != b'\xb7\x00':
        sys.exit(f'Expected a 64-bit ARM Linux executable: {binary.name}')


def assemble(args, connector, version, plugins):
    output = args.output.resolve()
    commit = subprocess.check_output(['git', '-C', ROOT, 'rev-parse', 'HEAD'], text=True).strip()
    trust = ROOT / 'deploy/publisher-keys.json'
    publisher = json.loads(trust.read_text())
    agent = args.agent.resolve()
    public_key = subprocess.check_output([agent, 'public-key', '--private-key', args.key], text=True).strip()
    if public_key != publisher['trusted_keys'][KEY_ID]:
        sys.exit('The signing key does not match the installed publisher trust')
    output.mkdir(parents=True, exist_ok=False)
    package = [sys.executable, ROOT / 'scripts/package-release.py', '--output', output,
               '--agent', agent, '--private-key', args.key, '--key-id', KEY_ID,
               '--repository', publisher['repository'], '--release', args.tag,
               '--version', version, '--build', commit]
    build = {'release': args.tag, 'version': version, 'source_commit': commit,
             'plugin_abi': 'paperphase_v0', 'update_protocol': 1, 'state_schema': 1}
    # The first stable catalog gives a fresh Pi an installable release for each baseline.
    selected = [connector] if connector else list(plugins) if args.tag == 'v1.0.0' else []
    for plugin_id in selected:
        metadata = plugins[plugin_id]
        if not connector and metadata['version'] != version:
            sys.exit(f'Baseline plugin version differs from the first stable host: {plugin_id}')
        module = args.wasm / (metadata['name'].replace('-', '_') + '.wasm')
        package.extend(['--plugin', f'{plugin_id}={module}'])
        if plugin_id == 'weather.open-meteo':
            icons = ROOT / PLUGINS[plugin_id] / 'assets'
            for name in WEATHER_ICONS:
                if not (icons / name).is_file():
                    sys.exit(f'Missing weather icon asset: {name}')
            package.extend(['--icons', f'{plugin_id}={icons}'])
    if connector:
        build['plugin_id'] = connector
    else:
        app = args.bins / 'paperphase'
        check_arm_binary(app)
        check_arm_binary(args.bins / 'paperphase-update-agent')
        package.extend(['--platform', PLATFORM, '--application', app])
        build.update(plugin_ids=list(plugins),
                     plugin_versions={key: meta['version'] for key, meta in plugins.items()})
    subprocess.run(package, check=True)
    (output / 'BUILD.json').write_text(json.dumps(build, indent=2) + '\n')
    if not connector:
        shutil.copyfile(trust, output / trust.name)
        write_bootstrap(args, output, plugins)
    checksums = []
    for path in sorted(output.iterdir()):
        if path.name != 'SHA256SUMS':
            with path.open('rb') as handle:
                digest = hashlib.file_digest(handle, 'sha256').hexdigest()
            checksums.append(f'{digest}  {path.name}\n')
    (output / 'SHA256SUMS').write_text(''.join(checksums))


WEATHER_ICONS = ['icons.json', *(f'icons-{n}.png' for n in [16, 24, 32, 48, 64])]


def write_bootstrap(args, output, plugins):
    bootstrap = {'bin/paperphase': args.bins / 'paperphase',
                 'bootstrap/paperphase-update-agent': args.bins / 'paperphase-update-agent',
                 'LICENSE-DejaVu.txt': ROOT / 'assets/fonts/LICENSE-DejaVu.txt',
                 'BUILD.json': output / 'BUILD.json'}
    for name in ['deploy/paperphase-managed.service', 'deploy/publisher-keys.json',
                 'docs/usage/foundation-harness.md', 'docs/usage/release-updates.md',
                 'scripts/configure-updates.py']:
        bootstrap[name] = ROOT / name
    # Preserve the grants from the tested definitions, including the offline and reference grants.
    bindings = json.loads((ROOT / 'plugins/bindings.example.json').read_text())
    example = json.loads((ROOT / 'examples/simulator/temperature-bindings.example.json').read_text())
    bindings['bindings'].extend(example['bindings'])
    for binding in bindings['bindings']:
        plugin_id = binding['connector_id']
        binding['wasm'] = f'{plugin_id}/plugin.wasm'
        if 'icon_manifest' in binding:
            binding['icon_manifest'] = f'{plugin_id}/icons.json'
        if 'reference_archive' in binding:
            binding['reference_archive']['cache'] = '../live/nta-reference.json'
    registration = (json.dumps(bindings, indent=2) + '\n').encode()
    bootstrap['LICENCE.md'] = ROOT / 'LICENCE.md'
    for connector, metadata in plugins.items():
        source = ROOT / PLUGINS[connector]
        prefix = f'plugins/{connector}/'
        bootstrap[prefix + 'plugin.wasm'] = args.wasm / (metadata['name'].replace('-', '_') + '.wasm')
        if (source / 'NOTICE.md').is_file():
            bootstrap[prefix + 'NOTICE.md'] = source / 'NOTICE.md'
        if connector == 'weather.open-meteo':
            icons = source / 'assets'
            for name in WEATHER_ICONS:
                bootstrap[prefix + name] = icons / name
            bootstrap[prefix + 'LICENSE'] = icons / 'meteocons/LICENSE'
    tarball = output / f'paperphase-bootstrap-{PLATFORM}.tar.gz'
    with tarball.open('wb') as raw, gzip.GzipFile(fileobj=raw, mode='wb', filename='', mtime=0) as compressed, \
            tarfile.open(fileobj=compressed, mode='w') as archive:
        entry = tarfile.TarInfo('paperphase/plugins/bindings.json')
        entry.size = len(registration)
        archive.addfile(entry, io.BytesIO(registration))
        for name, source in sorted(bootstrap.items()):
            if not source.is_file() or source.is_symlink():
                sys.exit(f'Missing regular bootstrap file: {name}')
            entry = tarfile.TarInfo('paperphase/' + name)
            entry.size = source.stat().st_size
            entry.mode = 0o755 if name.startswith(('bin/', 'bootstrap/', 'scripts/')) else 0o644
            with source.open('rb') as handle:
                archive.addfile(entry, handle)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--list-guest-packages', action='store_true')
    parser.add_argument('--bins', type=Path, default=Path('target/release'))
    parser.add_argument('--wasm', type=Path, default=Path('target/wasm32-unknown-unknown/release'))
    parser.add_argument('--agent', type=Path, default=Path('target/release/paperphase-update-agent'))
    parser.add_argument('--tag')
    parser.add_argument('--key', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    plugins = {connector: cargo_package(ROOT / folder) for connector, folder in PLUGINS.items()}
    app_version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
    connector = release_plugin(args.tag, app_version, plugins) if args.tag else None
    if args.list_guest_packages:
        for metadata in ([plugins[connector]] if connector else plugins.values()):
            print(metadata['name'])
    elif args.tag and args.key and args.output:
        assemble(args, connector, plugins[connector]['version'] if connector else app_version, plugins)
    else:
        parser.error('--tag, --key and --output are required to assemble a release')
