"""Contract tests for the installed advice. Runtime probes live in tests/e2e."""
import datetime
import json
import re
import subprocess
import unittest

from tools.evaluate import BASE, CLI, ROUTES, SKILL


class EngineGuides(unittest.TestCase):
    def test_engine_evidence(self):
        matrix = (SKILL / "docs/VERSION-SUPPORT.md").read_text(encoding="utf8")
        expected = {"godot": "4.7.2", "unity": "6000.0.23f1", "phaser": "3.90.0",
                    "kaplay": "3001.0.19", "bevy": "0.17"}
        for engine, version in expected.items():
            with self.subTest(engine=engine):
                row, = (line for line in matrix.splitlines() if line.lower().startswith(f"| {engine} |"))
                self.assertIn(version, row)
                self.assertIn("](https://", row)
                guide = (SKILL / "engines" / engine / "GUIDE.md").read_text(encoding="utf8")
                stamp, = re.findall(r"^## Version notes · (\d{4}-\d{2}-\d{2})$", guide, re.M)
                datetime.date.fromisoformat(stamp)
                self.assertGreaterEqual(guide.split("## Gotchas\n")[1].count("→"), 2)

    def test_mcp_reads_current_guides(self):
        paths = {"engine/" + p.parent.name: p for p in (SKILL / "engines").glob("*/GUIDE.md")}
        paths.update({"module" + r: SKILL / ROUTES[r] for r in ("/art", "/export", "/release")})
        paths["template/RELEASE_TEMPLATE.md"] = SKILL / "templates/RELEASE_TEMPLATE.md"
        for key, path in paths.items():
            with self.subTest(key=key):
                uri = "gda://" + key
                request = dict(jsonrpc="2.0", method="resources/read", params={"uri": uri}, id=1)
                raw = subprocess.check_output([CLI, "mcp"], cwd=BASE, timeout=10,
                                              input=(json.dumps(request) + "\n").encode())
                content, = json.loads(raw)["result"]["contents"]
                self.assertEqual(content["uri"], uri)
                self.assertEqual(
                    content["text"].replace("\r\n", "\n"),
                    path.read_text(encoding="utf8").replace("\r\n", "\n"),
                )
