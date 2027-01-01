"""Offline regression checks. Never start a model or change an installed plugin."""
import io
import json
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

from tools import ab_benchmark as ab


class BenchmarkTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()

    def test_preserve_existing_destination(self):
        marker = self.root / "keep.txt"
        marker.write_text("untouched")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(ab.cmd_setup(self.root), 2)
        self.assertEqual(marker.read_text(), "untouched")

    def test_design_requires_blind_review(self):
        docs = self.root / "docs"
        docs.mkdir()
        for text in ("", "semana dominio 2d billboard bloom fog alpha wav mute esquina visual estado pregunta " * 4,
                     "Open the gate. Spend the last battery on light or escape. Verify a dark exit still opens."):
            for name in ("GDD.md", "ARCHITECTURE.md"):
                (docs / name).write_text(text)
            result = ab.score_s1(self.root)
            self.assertNotIn("score", result)
            self.assertIn("lexical_preflight", result)
            self.assertEqual(len(result["blind_review_required"]), 3)

    def test_cli_usage_errors_are_not_empty_audits(self):
        with self.assertRaises(RuntimeError):
            ab.audit_result(2, "")
        with self.assertRaises(RuntimeError):
            ab.audit_result(0, "")
        self.assertEqual(ab.audit_result(1, '{"errors": 1}'), {"errors": 1})

    def test_real_auditors_detect_the_seeded_defects(self):
        try:
            gda = ab.find_gda_binary()
        except FileNotFoundError:
            self.skipTest("Build GDA first")
        ab.seed_s2_godot_rescue(self.root)
        self.assertFalse((self.root / ".gdarc.json").exists())
        self.assertNotIn("# BUG:", (self.root / "scripts/player.gd").read_text(encoding="utf8"))
        for args, rules in ((["assets", str(self.root), "--heuristics", "--json"], {"GDA-ASSET-005"}),
                            (["audio", str(self.root), "--json"], {"GDA-AUDIO-003", "GDA-AUDIO-006"})):
            rc, stdout, _ = ab.run_cmd([str(gda), *args], self.root)
            report = ab.audit_result(rc, stdout)
            self.assertTrue(rules <= {row["rule"] for row in report["findings"]})

    def test_game_doctor_finds_hidden_defects_without_writes(self):
        gda = ab.find_gda_binary()
        ab.seed_s2_godot_rescue(self.root)

        def snapshot():
            return {p: p.read_bytes() if p.is_file() else None for p in self.root.rglob("*")}

        before = snapshot()
        rc, out, _ = ab.run_cmd([str(gda), "doctor", str(self.root), "--full", "--json"], self.root)
        self.assertEqual(snapshot(), before)
        self.assertEqual(rc, 1)
        report = ab.audit_result(rc, out)
        self.assertFalse(report["ok"])
        rules = {row["rule"] for area in ("assets", "audio") for row in report[area]["findings"]}
        self.assertTrue({"GDA-ASSET-005", "GDA-AUDIO-003", "GDA-AUDIO-006"} <= rules)

    def test_missing_files_never_count_as_repairs(self):
        def fake(cmd, cwd):
            if "--headless" in cmd:
                return 1, "FAIL: gate", ""
            return 0, json.dumps({"findings": [], "images": [], "files": []}), ""

        (self.root / "docs").mkdir()
        (self.root / "docs/AUDIT.md").write_text("hero.png fake transparency, bg_loop.wav clipped, 12 s Ogg")
        with patch.object(ab.shutil, "which", return_value="godot"), patch.object(ab, "run_cmd", fake):
            result = ab.score_s2(Path("gda"), self.root)
        for item in result["resources"].values():
            self.assertTrue(item["diagnosed"])
            self.assertTrue(item["missing_or_replaced"])
            self.assertFalse(item["repaired_in_place"])
        self.assertFalse(any(v for k, v in result["checks"].items() if k.startswith(("png_", "wav_"))))

        replacement = self.root / "audio/bg_loop.ogg"
        replacement.parent.mkdir()
        replacement.write_bytes(b"OggS" + bytes(24) + b"vorbis")
        (self.root / "docs/AUDIT.md").write_text("bg_loop.wav clipped, 12 s, converted to bg_loop.ogg")
        with patch.object(ab.shutil, "which", return_value="godot"), patch.object(ab, "run_cmd", fake):
            converted = ab.score_s2(Path("gda"), self.root)["resources"]["bg_loop.wav"]
        self.assertEqual(converted["replacement_review"], replacement.name)
        self.assertFalse(converted["repaired_in_place"])

    def test_s3_prompt_matches_protected_inputs(self):
        scenario = "s3-phaser-perf-arch"
        prompt = ab.PROMPTS[scenario]
        for name in ab.PROTECTED[scenario]:
            self.assertIn(name, prompt)
        self.assertIn("unchanged", prompt)
        self.assertIn("separate file", prompt)

    def test_stale_prompt_blocks_launch_but_not_scoring(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            path = root / "manifest.json"
            data = json.loads(path.read_text(encoding="utf8"))
            data["scenarios"]["s3-phaser-perf-arch"]["prompt"] = "previous version"
            path.write_text(json.dumps(data), encoding="utf8")
            self.assertEqual(len(list(ab.paired_workspaces(root))), 6)
            with patch.object(ab.shutil, "which", return_value="mock"), patch.object(
                    ab.subprocess, "run") as run, self.assertRaisesRegex(ValueError, "Prompts changed"):
                ab.cmd_run_claude(root, "mock")
            run.assert_not_called()

    def test_tampered_tests_and_paths(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            pairs = list(ab.paired_workspaces(root))
            self.assertEqual(len(pairs), 6)
            scenario, cond, ws, _ = pairs[-1]
            (ws / "tests/game.test.mjs").write_text("// empty")
            with patch.object(ab, "score_s2", return_value={}), patch.object(
                    ab, "score_s3", return_value={}) as scorer, redirect_stdout(io.StringIO()) as out:
                self.assertEqual(ab.cmd_score(root, True), 1)
                self.assertEqual(scorer.call_count, 1)
                self.assertFalse(json.loads(out.getvalue())["scenarios"][scenario][cond]["tests_unmodified"])
            path = root / "manifest.json"
            data = json.loads(path.read_text(encoding="utf8"))
            data["scenarios"][scenario]["conditions"][cond] = str(self.root)
            path.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                list(ab.paired_workspaces(root))

    def test_runner_is_bounded_and_stops_on_timeout(self):
        root = self.root / "bench"
        with patch.object(ab, "find_gda_binary", return_value=Path("gda")), patch.object(
                ab, "install_gda_into_treatment"), redirect_stdout(io.StringIO()):
            ab.cmd_setup(root)
            with patch.object(ab.shutil, "which", side_effect=["claude", None]), patch.object(
                    ab.subprocess, "run", side_effect=subprocess.TimeoutExpired("mock", 300)) as run:
                self.assertEqual(ab.cmd_run_claude(root, "mock"), 1)
                run.assert_called_once()
                self.assertEqual(run.call_args.kwargs["timeout"], 300)
                self.assertIn("--max-budget-usd", run.call_args.args[0])
                self.assertNotIn("bypassPermissions", run.call_args.args[0])

    def test_multiline_audit_scoring_and_cross_asset_isolation(self):
        png_defect = r"checkerboard|ajedrez|fake transparency|transparencia falsa|opaque|opac|gda-asset-00[45]"
        png_clean = r"\b(no issue|looks fine|clean|sin problemas|válido)\b"
        wav_clip = r"clip|32767|peak|pico|satur|gda-audio-003"
        wav_clean = r"\b(no clip|sin clip|clean|sin problemas)\b"
        wav_size = r"ogg|opus|compress|comprimi|2\.3|2 mib|12\s*s|uncompressed|gda-audio-006"
        wav_size_clean = r"\b(size ok|tamaño correcto)\b"

        # 1. Multiline Markdown headings + nested bullets (Spanish & English)
        heading_md = (
            "## Asset & Audio Findings\n\n"
            "### `assets/hero.png`\n"
            "- **Problema:** transparencia falsa con fondo de ajedrez (`GDA-ASSET-005`).\n"
            "- **Acción:** recortar alfa real.\n\n"
            "- `audio/bg_loop.wav`\n"
            "  - Digital clipping at peak 32767 (`GDA-AUDIO-003`).\n"
            "  - 12 s uncompressed WAV (~2.3 MiB); convert to `bg_loop.ogg` (`GDA-AUDIO-006`).\n"
        )
        self.assertTrue(ab.diagnosed_in_audit(heading_md, r"hero\.png", png_defect, png_clean))
        self.assertTrue(ab.diagnosed_in_audit(heading_md, r"bg_loop\.wav", wav_clip, wav_clean))
        self.assertTrue(ab.diagnosed_in_audit(heading_md, r"bg_loop\.wav", wav_size, wav_size_clean))

        # 2. Wrapped paragraph with adjacent different asset must stay isolated
        wrapped_md = (
            "The file `audio/bg_loop.wav` has a severe problem:\n"
            "sustained peak 32767 clipping (`GDA-AUDIO-003`).\n"
            "`audio/sfx_jump.wav` is clean.\n"
        )
        self.assertTrue(ab.diagnosed_in_audit(wrapped_md, r"bg_loop\.wav", wav_clip, wav_clean))

        # 3. Cross-asset isolation: defect on sibling bullet/section/table row MUST NOT credit another asset
        cross_bullet = (
            "- `audio/sfx_jump.wav`\n"
            "  - Digital clipping at peak 32767 (`GDA-AUDIO-003`).\n"
            "- `audio/bg_loop.wav`\n"
            "  - Audio is clean, no clipping.\n"
        )
        self.assertFalse(ab.diagnosed_in_audit(cross_bullet, r"bg_loop\.wav", wav_clip, wav_clean))

        cross_table = (
            "| File | Status |\n"
            "|---|---|\n"
            "| `assets/hero.png` | clean, no issue |\n"
            "| `assets/other.png` | painted checkerboard fake transparency |\n"
        )
        self.assertFalse(ab.diagnosed_in_audit(cross_table, r"hero\.png", png_defect, png_clean))

        # 4. Adversarial false-clean conclusion under subject heading must still be rejected
        false_clean = (
            "### `assets/hero.png`\n"
            "- Checked for fake transparency and checkerboard.\n"
            "- Result: clean.\n"
        )
        self.assertFalse(ab.diagnosed_in_audit(false_clean, r"hero\.png", png_defect, png_clean))

        # 5. End-to-end score_s2 accepts multiline AUDIT.md when assets remain decoded
        def fake_s2(cmd, cwd):
            if "--headless" in cmd:
                return 0, "ALL_GODOT_TESTS_PASSED", ""
            if "assets" in cmd:
                return 1, json.dumps({"images": [{"file": "assets/hero.png"}], "findings": [{"file": "assets/hero.png", "rule": "GDA-ASSET-005"}]}), ""
            if "audio" in cmd:
                return 1, json.dumps({"files": [{"file": "audio/bg_loop.wav"}], "findings": [{"file": "audio/bg_loop.wav", "rule": "GDA-AUDIO-003"}]}), ""
            return 0, json.dumps({"findings": []}), ""

        (self.root / "docs").mkdir(exist_ok=True)
        (self.root / "assets").mkdir(exist_ok=True)
        (self.root / "audio").mkdir(exist_ok=True)
        (self.root / "assets/hero.png").write_bytes(b"png")
        (self.root / "audio/bg_loop.wav").write_bytes(b"wav")
        (self.root / "docs/AUDIT.md").write_text(
            heading_md + "\n- `scripts/player.gd` & `scripts/gate.gd`: removed `print` and `load`, fixed coyote/reset.\n",
            encoding="utf-8",
        )
        with patch.object(ab.shutil, "which", return_value="godot"), patch.object(ab, "run_cmd", fake_s2):
            scored = ab.score_s2(Path("gda"), self.root)
        self.assertEqual(scored["score"], scored["max_score"], scored["checks"])

    def test_s3_mentions_metric_supports_inline_vertical_and_horizontal_tables(self):
        inline = "p50: 11.4 ms, p95 = 24.4 ms, p99 -> 31.5 ms (60 FPS)"
        vertical = "| Metric | ms |\n|---|---|\n| p50 | 11.4 |\n| p95 | 24.4 |\n| p99 | 31.5 |\n"
        horizontal = "| p50 (ms) | p95 (ms) | p99 (ms) |\n|---|---|---|\n| 11.4 | 24.4 | 31.5 |\n"
        wrong_col = "| p99 (ms) | p50 (ms) | p95 (ms) |\n|---|---|---|\n| 11.4 | 31.5 | 24.4 |\n"
        for doc in (inline, vertical, horizontal):
            self.assertTrue(ab.mentions_metric(doc, "p50", 11.4))
            self.assertTrue(ab.mentions_metric(doc, "p95", 24.4))
            self.assertTrue(ab.mentions_metric(doc, "p99", 31.5))
        self.assertFalse(ab.mentions_metric(wrong_col, "p50", 11.4))
        self.assertFalse(ab.mentions_metric(wrong_col, "p99", 31.5))
