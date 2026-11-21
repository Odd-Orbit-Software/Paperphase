#!/usr/bin/env python3
"""Package the callback service with an explicit allowlist, never local secrets."""
import argparse
import gzip
import hashlib
import io
from pathlib import Path
import tarfile

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', required=True, type=Path)
args = parser.parse_args()
service = root / 'services/google-oauth-callback'
names = ['Dockerfile', '.dockerignore', 'package.json', 'server.mjs', 'relay.mjs',
         'broker.mjs', 'configuration.mjs', 'public.mjs', 'compose.yaml',
         'compose.shared.yaml', 'Caddyfile.example', 'README.md',
         'relay.test.mjs', 'broker.test.mjs', 'configuration.test.mjs',
         'public/index.html', 'public/privacy.html', 'public/error.html', 'public/style.css']
files = {}
for name in names:
    source = service / name
    if source.is_symlink() or not source.is_file():
        raise SystemExit('Missing regular service file: ' + name)
    files[name] = source.read_bytes()
files['DEPLOY.md'] = (root / 'docs/usage/google-calendar.md').read_bytes()
files['BUILD.txt'] = b'Paperphase 0.1.0 Google onboarding development bundle. Not a signed app release.\n'
files['SHA256SUMS'] = ''.join(hashlib.sha256(data).hexdigest() + '  ' + name + '\n'
                              for name, data in sorted(files.items())).encode()
args.output.parent.mkdir(parents=True, exist_ok=True)
with args.output.open('wb') as destination:
    with gzip.GzipFile(fileobj=destination, mode='wb', filename='', mtime=0) as compressed:
        with tarfile.open(fileobj=compressed, mode='w') as archive:
            for name, data in sorted(files.items()):
                entry = tarfile.TarInfo('google-oauth-callback/' + name)
                entry.size = len(data)
                entry.mode = 0o644
                archive.addfile(entry, io.BytesIO(data))
print(args.output)
print(hashlib.sha256(args.output.read_bytes()).hexdigest())
