import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
BIN = BASE / 'target/release' / ('gda.exe' if os.name == 'nt' else 'gda')
sys.path.insert(0, str(BASE / 'skills/2d-gamedev-architect-skill/scripts'))
from init_project import initialize
from validate_state import validate


class Runtime(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()

    def test_engines(self):
        for engine in ('godot', 'web', 'unity'):
            game = self.root / engine
            initialize(game, engine)
            file = game / 'docs/GDD.md'
            file.write_text('keep', encoding='utf8')
            self.assertEqual(initialize(game, engine), 0)
            self.assertEqual(file.read_text(encoding='utf8'), 'keep')
            self.assertEqual(validate(game)['Engine'], engine)
            with self.assertRaises(ValueError):
                initialize(game, 'unity' if engine == 'web' else 'web')

    @unittest.skipUnless(BIN.is_file(), 'Build the release CLI first')
    def test_install_and_bundled_scripts(self):
        import json
        hosts = json.loads((BASE / 'adapters/hosts.json').read_text(encoding='utf8'))
        expected = (BASE / 'runtime-files.txt').read_text(encoding='utf8').splitlines()
        for host, folder in hosts.items():
            root = self.root / host
            root.mkdir()
            subprocess.run([BIN, 'install', '--host', host, '--root', root], check=True, timeout=15)
            dest = root / folder / '2d-gamedev-architect-skill'
            actual = [p.relative_to(dest).as_posix() for p in dest.rglob('*') if p.is_file()]
            self.assertCountEqual(expected, actual)
            subprocess.run([BIN, 'install', '--host', host, '--root', root], check=True, timeout=15)
            for script, args in [('init_project', ['--engine', 'web', '--root', root]),
                                 ('doctor', [root]), ('validate_state', [root])]:
                subprocess.run([sys.executable, dest / 'scripts' / (script + '.py'), *args],
                               check=True, timeout=15)

    @unittest.skipUnless(BIN.is_file(), 'Build the release CLI first')
    def test_shared_install(self):
        subprocess.run([BIN, 'install', '--host', 'codex', '--root', self.root], check=True, timeout=15)
        dest = self.root / '.agents/skills/2d-gamedev-architect-skill'
        self.assertTrue(dest.is_dir())
        subprocess.run([BIN, 'install', '--host', 'antigravity', '--root', self.root], check=True, timeout=15)
        subprocess.run([BIN, 'install', '--host', 'claude', '--root', self.root], check=True, timeout=15)
        self.assertTrue((self.root / '.claude/skills/2d-gamedev-architect-skill').is_dir())
        marker = dest / 'SKILL.md'
        marker.write_text('custom', encoding='utf8')
        proc = subprocess.run([BIN, 'install', '--host', 'codex', '--root', self.root], capture_output=True, timeout=15)
        self.assertEqual(proc.returncode, 2)
        self.assertEqual(marker.read_text(encoding='utf8'), 'custom')

    def test_initializer_protects_checkout_but_not_installed_games(self):
        source = Path(__file__).resolve().parents[1] / 'skills/2d-gamedev-architect-skill'

        def run(base, nested, target):
            skill = base / nested / '2d-gamedev-architect-skill'
            for folder in ('scripts', 'templates'):
                shutil.copytree(source / folder, skill / folder)
            target.mkdir(parents=True, exist_ok=True)
            return subprocess.run([sys.executable, '-B', skill / 'scripts/init_project.py', '--root', target, '--engine', 'web'],
                                  capture_output=True, timeout=15)

        for index, subfolder in enumerate(('.', 'examples/new-game')):
            checkout = self.root / f'checkout{index}'
            checkout.mkdir()
            (checkout / 'runtime-files.txt').touch()
            self.assertNotEqual(run(checkout, 'skills', checkout / subfolder).returncode, 0)
            self.assertFalse((checkout / subfolder / 'docs').exists())
        for index, nested in enumerate(('.claude/skills', 'skills')):
            game = self.root / f'game{index}'
            result = run(game, nested, game)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((game / 'docs/STATE.md').is_file())

    def test_invalid_memory(self):
        initialize(self.root, 'web')
        file = self.root / 'docs/STATE.md'
        original = file.read_text(encoding='utf8')
        for suffix in ['Phase=/arch', 'invalid', 'A=value\n' * 31]:
            file.write_text(original + suffix, encoding='utf8')
            with self.assertRaises(ValueError):
                validate(self.root)
