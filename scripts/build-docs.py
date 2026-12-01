#!/usr/bin/env python3
"""Build a preview, or reconstruct the Pages site from published host tags."""
import argparse
import html
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

import yaml

ROOT = Path(__file__).resolve().parents[1]
PAGES = 'https://odd-orbit-software.github.io/Paperphase/'
HOST = re.compile(r'v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-foundation\.([1-9]\d*))?')
IMAGE = re.compile(r'!\[[^\]]*\]\(([^ )]+)\)')


def build(root, version, output, address):
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp)
        docs = stage / 'docs'
        config = yaml.safe_load((root / 'docs/site/mkdocs.yml').read_text())
        config.update(site_name=f'Paperphase · {version}', site_url=address, site_dir=str(output),
                      copyright=f'Required Notice: Copyright 2026 Odd Orbit Software. '
                                f'<a href="https://github.com/Odd-Orbit-Software/Paperphase/blob/{version}/LICENCE.md">'
                                f'Licence</a> · {version}')
        assets = docs / 'assets'
        assets.mkdir(parents=True)
        for file in ['web/assets/brand/paperphase.svg', 'docs/site/handbook.css',
                     'docs/design/images/readme-morning-board.png']:
            shutil.copy(root / file, assets)
        for entry in config['nav']:
            value, = entry.values()
            pages = [next(iter(row.values())) for row in value] if isinstance(value, list) else [value]
            for page in pages:
                if page.startswith('https://'):
                    continue
                source = root / 'docs' / ('site/index.md' if page == 'index.md' else page)
                destination = docs / page
                destination.parent.mkdir(exist_ok=True, parents=True)
                content = source.read_text().replace('RELEASE_TAG', version)
                destination.write_text(content)
                for image in IMAGE.findall(content):
                    target = (destination.parent / image).resolve()
                    if not target.is_relative_to(docs):
                        raise ValueError(f'Image outside handbook: {image}')
                    if not target.exists():
                        target.parent.mkdir(exist_ok=True, parents=True)
                        shutil.copyfile(source.parent / image, target)
        config_file = stage / 'mkdocs.yml'
        config_file.write_text(yaml.safe_dump(config, allow_unicode=True, sort_keys=False))
        subprocess.run([sys.executable, '-m', 'mkdocs', 'build', '--strict',
                        '--config-file', str(config_file)], check=True)


def version_key(tag):
    major, minor, patch, pre = HOST.fullmatch(tag).groups()
    return int(major), int(minor), int(patch), pre is None, int(pre or 0)


def archive(tags, output):
    supported = []
    for tag in tags:
        if not HOST.fullmatch(tag):
            continue
        tree = subprocess.check_output(['git', 'ls-tree', tag, '--', 'docs/site/mkdocs.yml'], cwd=ROOT)
        if tree:
            supported.append(tag)
    supported = sorted(set(supported), key=version_key, reverse=True)
    if not supported:
        raise SystemExit('No published host tag contains a handbook.')
    latest = next((tag for tag in supported if '-' not in tag), supported[0])
    # Build the root first. MkDocs cleans its own destination before each build.
    for tag, destination in [(latest, output), *((tag, output / tag) for tag in supported)]:
        with tempfile.TemporaryDirectory() as temp:
            source = Path(temp)
            tar = source / 'docs.tar'
            subprocess.run(['git', 'archive', '-o', tar, tag, 'docs', 'web/assets/brand'],
                           cwd=ROOT, check=True)
            with tarfile.open(tar) as files:
                files.extractall(source, filter='data')
            build(source, tag, destination, PAGES if destination == output else PAGES + tag + '/')
    listing = ''.join(f'<li><a href="../{html.escape(tag)}/">{html.escape(tag)}</a></li>' for tag in supported)
    directory = output / 'versions'
    directory.mkdir()
    (directory / 'index.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1"><title>Paperphase handbooks</title>'
        '<main style="max-width:45rem;margin:3rem auto;padding:1rem;font:1.15rem/1.6 system-ui">'
        f'<a href="../">Paperphase handbook</a><h1>Choose a version</h1><ul>{listing}</ul>'
        '<p>Versioned handbooks start at 1.0.0. Earlier releases include documentation in their source archives.</p></main></html>')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--preview', nargs='?', const='workspace', metavar='VERSION')
    mode.add_argument('--releases', type=Path, help='JSON array of published tag names')
    args = parser.parse_args()
    output = args.output.resolve()
    if output.exists() and any(output.iterdir()):
        parser.error('Choose an empty output directory.')
    if args.preview:
        version = args.preview
        if version == 'workspace':
            version = 'v' + tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
        if not HOST.fullmatch(version):
            parser.error('Use a host version tag for the preview.')
        build(ROOT, version, output, PAGES)
    else:
        archive(json.loads(args.releases.read_text()), output)
