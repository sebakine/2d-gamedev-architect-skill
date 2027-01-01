"""Automated Rust <-> Python parity tests to prevent silent rule divergence."""
import json
import os
import subprocess
import sys
import struct
import tempfile
import unittest
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
RUST_BIN = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
TEMPLATE = (BASE / "skills/2d-gamedev-architect-skill/templates/STATE_TEMPLATE.md").read_text(encoding="utf8")


class ParityTests(unittest.TestCase):
    @unittest.skipUnless(RUST_BIN.is_file(), "Build the release CLI first")
    def test_init_checks_web_markers_before_writing(self):
        cases = [
            ({"dependencies": {"phaser": "3"}}, "godot", False),
            ({"devDependencies": {"kaplay": "3"}}, "bevy", False),
            ({"dependencies": {"kaplay": "3", "phaser": "3"}}, "web", False),
            ({"dependencies": {"phaser": "3"}}, "web", True),
            ({"devDependencies": {"eslint": "9"}}, "unity", True),
        ]
        for cmd in ([RUST_BIN, "init"], [sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py"]):
            for package, engine, valid in cases:
                with self.subTest(cmd=cmd, package=package), tempfile.TemporaryDirectory() as tmp:
                    path = Path(tmp) / "package.json"
                    path.write_text(json.dumps(package), encoding="utf8")
                    result = subprocess.run(
                        [*cmd, "--engine", engine, "--root", tmp],
                        capture_output=True,
                        timeout=15,
                    )
                    self.assertEqual(result.returncode, 0 if valid else 2, result.stderr)
                    if not valid:
                        self.assertEqual(list(Path(tmp).iterdir()), [path])

    @unittest.skipUnless(RUST_BIN.is_file(), "Build the release CLI first")
    def test_audio_rejects_isolated_nonfinite_samples(self):
        with tempfile.TemporaryDirectory() as tmp:
            for fmt, width in (("f", 4), ("d", 8)):
                for value in (0.25, float("nan"), float("inf"), -float("inf")):
                    data = struct.pack("<" + fmt * 2, 0.5, value)
                    header = struct.pack("<4sI4s4sIHHIIHH4sI", b"RIFF", 36 + len(data),
                                         b"WAVE", b"fmt ", 16, 3, 1, 48000, 48000 * width,
                                         width, width * 8, b"data", len(data))
                    (Path(tmp) / "test.wav").write_bytes(header + data)
                    result = subprocess.run(
                        [RUST_BIN, "audio", tmp, "--strict", "--json"],
                        capture_output=True,
                        timeout=15,
                    )
                    self.assertEqual(result.returncode, 0 if value == 0.25 else 1, result.stderr)
                    if value != 0.25:
                        self.assertEqual(json.loads(result.stdout)["findings"][0]["rule"], "GDA-AUDIO-001")

    @unittest.skipUnless(RUST_BIN.is_file(), "Build the release CLI first")
    def test_bevy_marker_is_a_dependency(self):
        cases = [('[package]\nname="bevy-notes"\n# bevy', 0),
                 ('[dependencies]\nbevy_utils="0.17"', 0),
                 ('[dependencies]\nbevy="0.17"', 2),
                 ('[workspace.dependencies]\nbevy = "0.17"', 2)]
        for cmd in ([RUST_BIN, "init"], [sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py"]):
            for cargo, expected in cases:
                with self.subTest(cmd=cmd, cargo=cargo), tempfile.TemporaryDirectory() as tmp:
                    (Path(tmp) / "Cargo.toml").write_text(cargo, encoding="utf8")
                    result = subprocess.run(
                        [*cmd, "--engine", "godot", "--root", tmp],
                        capture_output=True,
                        timeout=15,
                    )
                    self.assertEqual(result.returncode, expected, result.stderr)

    @unittest.skipUnless(RUST_BIN.is_file(), "Build the release CLI first")
    def test_init_minimal_and_layered_parity(self):
        for layered in (False, True):
            with self.subTest(layered=layered), tempfile.TemporaryDirectory() as tmp:
                rs_dir = Path(tmp) / "rs"
                py_dir = Path(tmp) / "py"
                rs_dir.mkdir()
                py_dir.mkdir()
                extra = ["--layered"] if layered else []
                subprocess.run([RUST_BIN, "init", "--engine", "web", "--root", str(rs_dir), *extra],
                               check=True, capture_output=True, timeout=15)
                subprocess.run([sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py", "--engine", "web", "--root", str(py_dir), *extra],
                               check=True, capture_output=True, timeout=15)
                rs_tree = sorted(p.relative_to(rs_dir).as_posix() for p in rs_dir.rglob("*"))
                py_tree = sorted(p.relative_to(py_dir).as_posix() for p in py_dir.rglob("*"))
                self.assertEqual(rs_tree, py_tree)
                self.assertEqual((rs_dir / "src/features/Movement/Domain").is_dir(), layered)

    def test_schemas_are_valid_json(self):
        for name in ("state.schema.json", "review.schema.json", "gdarc.schema.json"):
            data = json.loads((BASE / "schemas" / name).read_text(encoding="utf8"))
            self.assertIn("$schema", data)
            self.assertIn("title", data)

    def test_state_validation_parity_between_rust_and_python(self):
        if not RUST_BIN.is_file():
            self.skipTest("Release binary not built; run cargo build --release --locked")
        cases = [
            ("valid", TEMPLATE.replace("Engine=undecided", "Engine=godot"), True),
            ("unknown_phase", TEMPLATE.replace("Phase=/pitch", "Phase=/bogus"), False),
            ("unknown_engine", TEMPLATE.replace("Engine=undecided", "Engine=unreal"), False),
            ("unknown_lock", TEMPLATE.replace("Locked=none", "Locked=MissingKey"), False),
            ("mixed_none_lock", TEMPLATE.replace("Locked=none", "Locked=none,Engine"), False),
            ("duplicate_key", TEMPLATE + "\nEngine=web\n", False),
            (
                "over_30_lines",
                TEMPLATE + "\n" + "\n".join(f"Extra{i}=ok" for i in range(25)),
                False,
            ),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            (root / "project.godot").write_text("config_version=5\n", encoding="utf8")
            state_file = root / "docs/STATE.md"
            for label, content, expected_ok in cases:
                with self.subTest(label=label):
                    state_file.write_text(content, encoding="utf8")
                    py = subprocess.run(
                        [sys.executable, str(BASE / "skills/2d-gamedev-architect-skill/scripts/validate_state.py"), str(root)],
                        capture_output=True,
                        timeout=15,
                    )
                    rs = subprocess.run(
                        [str(RUST_BIN), "validate", str(root), "--json"],
                        capture_output=True,
                        timeout=15,
                    )
                    self.assertEqual(py.returncode == 0, expected_ok, f"Python mismatch on {label}")
                    self.assertEqual(rs.returncode == 0, expected_ok, f"Rust mismatch on {label}")

    def test_hosts_parity_between_rust_and_python(self):
        if not RUST_BIN.is_file():
            self.skipTest("Release binary not built")
        hosts = json.loads((BASE / "adapters/hosts.json").read_text(encoding="utf8"))
        out = subprocess.check_output([str(RUST_BIN), "hosts"], text=True, timeout=15)
        for host in hosts:
            self.assertIn(f"{host}:", out)

    @unittest.skipUnless(RUST_BIN.is_file(), "Build the release CLI first")
    def test_init_canvas_conflict_and_undecided_state_parity(self):
        for cmd in ([RUST_BIN, "init"], [sys.executable, BASE / "skills/2d-gamedev-architect-skill/scripts/init_project.py"]):
            with self.subTest(cmd=cmd, case="canvas_conflict"), tempfile.TemporaryDirectory() as tmp:
                html = Path(tmp) / "index.html"
                html.write_text("<canvas id='g'></canvas><script src='main.js'></script>", encoding="utf8")
                res = subprocess.run([*cmd, "--engine", "godot", "--root", tmp], capture_output=True, timeout=15)
                self.assertEqual(res.returncode, 2, res.stderr)
            with self.subTest(cmd=cmd, case="undecided_state"), tempfile.TemporaryDirectory() as tmp:
                docs = Path(tmp) / "docs"
                docs.mkdir()
                (docs / "STATE.md").write_text(TEMPLATE, encoding="utf8")
                res = subprocess.run([*cmd, "--engine", "godot", "--root", tmp], capture_output=True, timeout=15)
                self.assertEqual(res.returncode, 0, res.stderr)


if __name__ == "__main__":
    unittest.main()
