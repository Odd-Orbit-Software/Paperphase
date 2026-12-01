"""Regression checks for standalone and legacy package version selection."""
import runpy
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
package_version = runpy.run_path(str(SCRIPTS / 'package-release.py'))['package_version']
release_plugin = runpy.run_path(str(SCRIPTS / 'assemble-pi-release.py'))['release_plugin']


class PluginReleaseTests(unittest.TestCase):
    def test_crate_versions_select_only_the_requested_connector(self):
        plugins = {'weather.open-meteo': {'version': '0.2.1'}, 'calendar.google': {'version': '0.1.0'}}
        tag = 'plugin-weather.open-meteo-v0.2.1'
        self.assertEqual(release_plugin(tag, '0.1.0', plugins), 'weather.open-meteo')
        self.assertEqual(package_version(tag, None, None, ['weather.open-meteo=a.wasm']), '0.2.1')
        with self.assertRaises(SystemExit):
            release_plugin('plugin-calendar.google-v0.2.1', '0.1.0', plugins)

    def test_mixed_payload_or_wrong_version_cannot_take_a_plugin_tag(self):
        tag = 'plugin-calendar.google-v0.1.1'
        for version, app, plugins in [
            ('0.1.0', None, ['calendar.google=a.wasm']),
            (None, None, ['weather.open-meteo=a.wasm']),
            (None, 'paperphase', ['calendar.google=a.wasm']),
            (None, None, ['calendar.google=a.wasm', 'weather.open-meteo=b.wasm']),
        ]:
            with self.subTest(version=version, app=app, plugins=plugins), self.assertRaises(ValueError):
                package_version(tag, version, app, plugins)

    def test_foundation_tags_keep_the_workspace_version(self):
        tag = 'v0.1.0-foundation.3'
        self.assertIsNone(release_plugin(tag, '0.1.0', {}))
        self.assertEqual(package_version(tag, None, 'paperphase', ['calendar.google=a.wasm']), '0.1.0')

    def test_stable_host_tag_matches_the_workspace(self):
        self.assertIsNone(release_plugin('v1.0.0', '1.0.0', {}))
        self.assertEqual(package_version('v1.0.0', None, 'paperphase', []), '1.0.0')
        with self.assertRaises(SystemExit):
            release_plugin('v1.1.0', '1.0.0', {})
        with self.assertRaises(ValueError):
            package_version('v1.0.0', '0.1.0', 'paperphase', [])

    def test_bootstrap_registration_matches_the_packaged_modules(self):
        import json
        import tarfile
        import tempfile
        from types import SimpleNamespace

        assembler = runpy.run_path(str(SCRIPTS / 'assemble-pi-release.py'))
        root = SCRIPTS.parent
        plugins = {key: assembler['cargo_package'](root / folder)
                   for key, folder in assembler['PLUGINS'].items()}
        with tempfile.TemporaryDirectory() as temp:
            work = Path(temp)
            output = work / 'output'
            output.mkdir()
            (output / 'BUILD.json').write_text('{}')
            for name in ['paperphase', 'paperphase-update-agent']:
                (work / name).write_bytes(b'test binary')
            for meta in plugins.values():
                (work / (meta['name'].replace('-', '_') + '.wasm')).write_bytes(b'test guest')
            assembler['write_bootstrap'](SimpleNamespace(bins=work, wasm=work), output, plugins)
            with tarfile.open(next(output.glob('*.tar.gz'))) as archive:
                bindings = json.load(archive.extractfile('paperphase/plugins/bindings.json'))['bindings']
                self.assertEqual({entry['connector_id'] for entry in bindings}, set(plugins))
                for entry in bindings:
                    self.assertIn('paperphase/plugins/' + entry['wasm'], archive.getnames())
                    if 'icon_manifest' in entry:
                        self.assertIn('paperphase/plugins/' + entry['icon_manifest'], archive.getnames())
                self.assertIn('Required Notice: Copyright', archive.extractfile('paperphase/LICENCE.md').read().decode())
