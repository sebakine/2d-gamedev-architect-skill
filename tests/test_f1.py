"""Offline bilingual CLI regression cases and release fan-in failures."""
import json
import re
import tempfile
import unittest
import zipfile
from pathlib import Path

from tools import consolidate, evaluate, package_candidate as pkg


class Intent(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.state = self.root / "docs/STATE.md"
        self.state.parent.mkdir()
        self.ready = (evaluate.TEMPLATE.replace("Loop=undecided", "Loop=escape")
                      .replace("Slice=unplanned", "Slice=room").replace("Contracts=pending", "Contracts=confirmed")
                      .replace("Phase=/pitch", "Phase=/qa"))
        self.state.write_text(self.ready)

    def test_languages(self):
        cases = (evaluate.BASE / "tests/evaluations/intents.tsv").read_text(encoding="utf8").splitlines()
        self.assertEqual(len(cases), 60)
        coverage = set()
        for row in cases:
            route, en, es = row.split("\t")
            coverage.add(route)
            for prompt in (en, es):
                with self.subTest(prompt=prompt):
                    args = ("next", ".", "--intent", prompt)
                    if route == "-":
                        evaluate.invoke(self.root, *args, expected=2)
                    else:
                        hint = evaluate.invoke(self.root, *args)
                        self.assertEqual(hint["requested"], route)
                        self.assertEqual(hint["route"], "/qa" if route == "/resume" else route)
                        self.assertEqual(hint["module"], evaluate.ROUTES[hint["route"]])
        self.assertEqual(coverage, set(evaluate.ROUTES) | {"-"})
        self.assertEqual(self.state.read_text(), self.ready)
        self.assertEqual(list(self.root.rglob("*.*")), [self.state])

    def test_website_examples_reach_the_shown_route(self):
        page = (evaluate.BASE / "site/index.html").read_text(encoding="utf8")
        examples = re.findall(r'class="said"[^>]*>\{\{([^|]+)\|([^}]+)\}\}</p>\s*<div class="reply"><a[^>]*>(/[\w-]+)</a>', page)
        self.assertEqual(len(examples), 5)
        for *prompts, route in examples:
            for prompt in prompts:
                with self.subTest(prompt=prompt):
                    self.assertEqual(evaluate.invoke(self.root, "next", ".", "--intent", prompt)["requested"], route)

    def test_first_game_playtest_and_doctor(self):
        self.state.unlink()
        for route, prompts in [
            ("/pitch", ("First Game", "Quiero crear mi primer juego", "Create my first game")),
            ("/playtest", ("Test my first game", "Prueba mi juego", "Playtest")),
            ("/doctor", ("Game Doctor", "Diagnostica mi juego", "Revisa que falla en mi juego")),
        ]:
            for prompt in prompts:
                with self.subTest(prompt=prompt):
                    data = evaluate.invoke(self.root, "next", ".", "--intent", prompt)
                    self.assertEqual(data["route"], route)
                    self.assertEqual(data["module"], evaluate.ROUTES[route])
        for prompt in ("No pruebes mi juego", "Do not test my game", "Game Doctor or playtest?"):
            evaluate.invoke(self.root, "next", ".", "--intent", prompt, expected=2)
        self.assertEqual(list(self.root.iterdir()), [self.state.parent])
        self.assertFalse(list(self.state.parent.iterdir()))
        (self.root / "project.godot").touch()
        (self.root / "ProjectSettings").mkdir()
        (self.root / "ProjectSettings/ProjectVersion.txt").touch()
        self.assertEqual(evaluate.invoke(self.root, "next", ".", "--intent", "First Game")["route"], "/doctor")

    def test_gates(self):
        self.state.unlink()
        self.assertEqual(evaluate.invoke(self.root, "next", ".", "--intent", "prototipo")["route"], "/pitch")
        self.state.write_text(self.ready.replace("Engine=undecided", "Engine=unity"))
        (self.root / "project.godot").touch()
        self.assertEqual(evaluate.invoke(self.root, "next", ".", "--intent", "prototipo")["route"], "/doctor")
        evaluate.invoke(self.root, "next", ".", "prototipo", expected=2)


class Matrix(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.output = self.root / "final"
        self.folders = []
        for index, target in enumerate(pkg.TARGETS):
            folder = self.root / f"gda-candidate-{index}" / "candidate"
            self.folders.append(folder)
            folder.mkdir(parents=True)
            cli = f"gda-{target}.zip"
            for name in sorted(consolidate.PORTABLE | {cli}):
                with zipfile.ZipFile(folder / name, "w") as z:
                    entry = ("gda.exe" if "windows" in target else "gda") if name == cli else "LICENSE"
                    z.writestr(entry, name)
            self.seal(folder, target)

    def seal(self, folder, target):
        artifacts = [dict(name=p.name, sha256=pkg.sha256_file(p), bytes=p.stat().st_size)
                     for p in sorted(folder.glob("*.zip"))]
        (folder / "SHA256SUMS.txt").write_text("".join("{sha256}  {name}\n".format(**r) for r in artifacts))
        (folder / "candidate-manifest.json").write_text(json.dumps(dict(
            built_on=dict(rustc_host=target), current_cli_version=pkg.current_version(), artifacts=artifacts)))

    def test_collect(self):
        self.assertEqual(len(consolidate.collect(self.root, self.output, expected_tag=f"v{pkg.current_version()}")), 9)
        self.assertEqual(len(list(self.output.iterdir())), 10)

    def test_tag_mismatch_rejected(self):
        with self.assertRaisesRegex(ValueError, "does not match Cargo.toml"):
            consolidate.collect(self.root, self.output, expected_tag="v9.9.9")

    def test_bad_rows(self):
        sums = self.folders[0] / "SHA256SUMS.txt"
        rows = sums.read_text().splitlines(True)
        for suffix in (rows[0], "0" * 64 + "  ../file.zip", "", "1" * 64 + "  missing.zip"):
            sums.write_text("".join(rows[:-1]) + suffix)
            with self.assertRaises(ValueError):
                consolidate.collect(self.root, self.output)
            self.assertFalse(self.output.exists())

    def test_bad_hash(self):
        next(self.folders[0].glob("*.zip")).write_bytes(b"changed")
        with self.assertRaises(ValueError):
            consolidate.collect(self.root, self.output)

    def test_portable_drift(self):
        with zipfile.ZipFile(self.folders[1] / "gda-plugin-cursor.zip", "a") as z:
            z.writestr("extra", "changed")
        self.seal(self.folders[1], pkg.TARGETS[1])
        with self.assertRaisesRegex(ValueError, "Different portable"):
            consolidate.collect(self.root, self.output)

    def test_missing_target(self):
        self.folders[0].rename(self.root / "skipped")
        with self.assertRaisesRegex(ValueError, "Missing build"):
            consolidate.collect(self.root, self.output)
