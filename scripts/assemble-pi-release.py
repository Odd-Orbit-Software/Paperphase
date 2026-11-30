#!/usr/bin/env python3
"""Assemble a Pi release from the tagged binaries, guests and public repository files."""
import argparse
import gzip
import hashlib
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
    'generic.json': 'plugins/generic-json',
    'calendar.google': 'plugins/google-calendar',
}


def cargo_package(directory):
    return tomllib.loads((directory / 'Cargo.toml').read_text())['package']['name']


def assemble(args):
    output = args.output.resolve()
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
    if not re.fullmatch(r'v' + re.escape(version) + r'-foundation\.[1-9][0-9]*', args.tag):
        sys.exit('Expected a foundation tag for the workspace version')
    commit = subprocess.check_output(['git', '-C', ROOT, 'rev-parse', 'HEAD'], text=True).strip()
    trust = ROOT / 'deploy/publisher-keys.json'
    publisher = json.loads(trust.read_text())
    agent = args.agent.resolve()
    public_key = subprocess.check_output([agent, 'public-key', '--private-key', args.key], text=True).strip()
    if public_key != publisher['trusted_keys'][KEY_ID]:
        sys.exit('The signing key does not match the installed publisher trust')
    app = args.bins / 'paperphase'
    supervisor = args.bins / 'paperphase-update-agent'
    for binary in [app, supervisor]:
        with binary.open('rb') as handle:
            header = handle.read(20)
        if header[:6] != b'\x7fELF\x02\x01' or header[18:20] != b'\xb7\x00':
            sys.exit(f'Expected a 64-bit ARM Linux executable: {binary.name}')
    output.mkdir(parents=True, exist_ok=False)
    package = [sys.executable, ROOT / 'scripts/package-release.py', '--output', output,
               '--agent', agent, '--private-key', args.key, '--key-id', KEY_ID,
               '--repository', publisher['repository'], '--release', args.tag,
               '--version', version, '--build', commit, '--platform', PLATFORM, '--application', app]
    bootstrap = {'bin/paperphase': app, 'bootstrap/paperphase-update-agent': supervisor,
                 'LICENSE-DejaVu.txt': ROOT / 'assets/fonts/LICENSE-DejaVu.txt'}
    for name in ['deploy/paperphase-managed.service', 'deploy/publisher-keys.json',
                 'docs/usage/foundation-harness.md', 'docs/usage/release-updates.md',
                 'scripts/configure-updates.py']:
        bootstrap[name] = ROOT / name
    for connector, folder in PLUGINS.items():
        source = ROOT / folder
        wasm = args.wasm / (cargo_package(source).replace('-', '_') + '.wasm')
        package.extend(['--plugin', f'{connector}={wasm}'])
        prefix = f'plugins/{connector}/'
        bootstrap[prefix + 'plugin.wasm'] = wasm
        if (source / 'NOTICE.md').is_file():
            bootstrap[prefix + 'NOTICE.md'] = source / 'NOTICE.md'
        if connector == 'weather.open-meteo':
            icons = source / 'assets'
            package.extend(['--icons', f'{connector}={icons}'])
            for name in ['icons.json', *(f'icons-{n}.png' for n in [16, 24, 32, 48, 64])]:
                bootstrap[prefix + name] = icons / name
            bootstrap[prefix + 'LICENSE'] = icons / 'meteocons/LICENSE'
    subprocess.run(package, check=True)
    build = {'release': args.tag, 'version': version, 'source_commit': commit,
             'platform': PLATFORM, 'plugin_abi': 'paperphase_v0', 'plugin_ids': list(PLUGINS),
             'update_protocol': 1, 'state_schema': 1}
    (output / 'BUILD.json').write_text(json.dumps(build, indent=2) + '\n')
    bootstrap['BUILD.json'] = output / 'BUILD.json'
    shutil.copyfile(trust, output / trust.name)
    tarball = output / f'paperphase-bootstrap-{PLATFORM}.tar.gz'
    with tarball.open('wb') as raw, gzip.GzipFile(fileobj=raw, mode='wb', filename='', mtime=0) as compressed, \
            tarfile.open(fileobj=compressed, mode='w') as archive:
        for name, source in sorted(bootstrap.items()):
            if not source.is_file() or source.is_symlink():
                sys.exit(f'Missing regular bootstrap file: {name}')
            entry = tarfile.TarInfo('paperphase/' + name)
            entry.size = source.stat().st_size
            entry.mode = 0o755 if name.startswith(('bin/', 'bootstrap/', 'scripts/')) else 0o644
            with source.open('rb') as handle:
                archive.addfile(entry, handle)
    checksums = []
    for path in sorted(output.iterdir()):
        if path.name != 'SHA256SUMS':
            with path.open('rb') as handle:
                digest = hashlib.file_digest(handle, 'sha256').hexdigest()
            checksums.append(f'{digest}  {path.name}\n')
    (output / 'SHA256SUMS').write_text(''.join(checksums))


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
    if args.list_guest_packages:
        for folder in PLUGINS.values():
            print(cargo_package(ROOT / folder))
    elif args.tag and args.key and args.output:
        assemble(args)
    else:
        parser.error('--tag, --key and --output are required to assemble a release')
