"""Fase 8B validation tests for the isolated Claude Official Directory plugin (v1.5.1)."""
import json
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from tools import check_phase0

BASE = Path(__file__).resolve().parents[1]
PLUGIN_DIR = BASE / "plugins/gda"
LIVE_BASELINE_COMMIT = "416d558"
CANONICAL_APACHE_URLS = {
    "http://www.apache.org/licenses/",
    "http://www.apache.org/licenses/LICENSE-2.0",
}


def has_git_commit(rev: str) -> bool:
    proc = subprocess.run(
        ["git", "cat-file", "-e", f"{rev}^{{commit}}"],
        cwd=BASE,
        capture_output=True,
        timeout=15,
    )
    return proc.returncode == 0


class ClaudeDirectoryPluginValidation(unittest.TestCase):
    def test_policy_and_structural_integrity(self):
        check_phase0.audit_directory_policy(PLUGIN_DIR)
        check_phase0.audit_claude_plugin_integrity(BASE)

    def test_isolated_clean_copy_install_and_29_workflows(self):
        with tempfile.TemporaryDirectory(prefix="gda claude 8b á ") as tmp:
            dest = Path(tmp) / "gda-installed"
            shutil.copytree(PLUGIN_DIR, dest, symlinks=True)

            # Verify zero symlinks and zero double-nested skill folders.
            for path in dest.rglob("*"):
                self.assertFalse(path.is_symlink(), f"Unexpected symlink in plugin copy: {path}")
            self.assertFalse((dest / "skills/skills").exists())

            manifest = json.loads((dest / ".claude-plugin/plugin.json").read_text(encoding="utf8"))
            self.assertEqual(manifest["name"], "gda")
            self.assertEqual(manifest["version"], check_phase0.CLAUDE_PLUGIN_VERSION)
            self.assertEqual(manifest["license"], "Apache-2.0")
            self.assertIn("2.5d", manifest["keywords"])

            skill_root = dest / "skills/gda"
            routes = json.loads((skill_root / "routes.json").read_text(encoding="utf8"))
            skill_md = (skill_root / "SKILL.md").read_text(encoding="utf8")
            self.assertEqual(len(routes), 29)
            for cmd, rel_mod in routes.items():
                mod_path = skill_root / rel_mod
                self.assertTrue(mod_path.is_file(), f"Missing workflow module for {cmd}")
                first_line = mod_path.read_text(encoding="utf8").splitlines()[0]
                self.assertTrue(first_line.startswith("# "), f"Module {rel_mod} missing heading")
                self.assertRegex(skill_md, rf"(?<!\S){re.escape(cmd)}(?!\S)", f"Route {cmd} missing in SKILL.md")

            shader_agent = (dest / "agents/shader-vfx-artist.md").read_text(encoding="utf8")
            self.assertNotIn("Verify `0` matches", shader_agent)
            self.assertIn("preserve shader alpha cleanly", shader_agent)

            claude_bin = shutil.which("claude")
            if claude_bin:
                for label, target in (("marketplace-root", BASE), ("isolated-plugin", dest)):
                    proc = subprocess.run(
                        [claude_bin, "plugin", "validate", str(target)],
                        capture_output=True,
                        text=True,
                        encoding="utf8",
                        errors="replace",
                        timeout=30,
                    )
                    output = proc.stdout + proc.stderr
                    self.assertEqual(proc.returncode, 0, f"{label} validation failed:\n{output}")
                    self.assertNotIn("also holds a marketplace manifest", output)

    def test_baseline_diff_against_live_416d558(self):
        if not has_git_commit(LIVE_BASELINE_COMMIT):
            self.skipTest(f"Commit {LIVE_BASELINE_COMMIT} not present in shallow clone")

        out = subprocess.check_output(
            ["git", "ls-tree", "-r", "--name-only", LIVE_BASELINE_COMMIT, "plugins/gda", ".claude-plugin"],
            cwd=BASE,
            text=True,
            timeout=15,
        )
        old_files = {
            rel: subprocess.check_output(
                ["git", "show", f"{LIVE_BASELINE_COMMIT}:{rel}"],
                cwd=BASE,
                text=True,
                encoding="utf8",
                errors="replace",
                timeout=15,
            )
            for rel in out.splitlines()
        }
        new_files = {}
        for folder in ("plugins/gda", ".claude-plugin"):
            for path in sorted((BASE / folder).rglob("*")):
                if path.is_file():
                    new_files[path.relative_to(BASE).as_posix()] = path.read_text(encoding="utf8", errors="replace")

        uri_re = re.compile(r"(?:[a-zA-Z][a-zA-Z0-9+.-]*://[^\s)\"'<>]+|mailto:[^\s)\"'<>]+|\bwww\.[^\s)\"'<>]+)", re.I)
        old_urls = {u for txt in old_files.values() for u in uri_re.findall(txt)}
        new_urls = {u for txt in new_files.values() for u in uri_re.findall(txt)}
        self.assertEqual(new_urls - old_urls, CANONICAL_APACHE_URLS)
        self.assertEqual(old_urls - new_urls, set())

        # Every non-LICENSE file must introduce zero globally or per-file new word.tld tokens.
        dot_re = re.compile(r"\b[a-zA-Z0-9_-]+\.[a-zA-Z]{2,12}\b")
        old_dots = {m.lower() for txt in old_files.values() for m in dot_re.findall(txt)}
        unexpected_dots = {}
        for rel, txt in new_files.items():
            if rel == "plugins/gda/LICENSE" or rel.endswith(".png"):
                continue
            old_file_dots = {m.lower() for m in dot_re.findall(old_files.get(rel, ""))}
            for m in dot_re.findall(txt):
                low = m.lower()
                if low not in old_dots or (rel in old_files and low not in old_file_dots):
                    unexpected_dots.setdefault(rel, []).append(m)
        self.assertEqual(unexpected_dots, {}, f"Unexpected new word.tld tokens: {unexpected_dots}")

        # Verify SKILL.md token economy vs live 1.2.3 (416d558) when tiktoken is installed.
        try:
            import tiktoken
        except ImportError:
            self.skipTest("tiktoken not installed")
        enc = tiktoken.get_encoding("o200k_base")
        live_tokens = len(enc.encode(old_files["plugins/gda/skills/gda/SKILL.md"]))
        prep_tokens = len(enc.encode(new_files["plugins/gda/skills/gda/SKILL.md"]))
        self.assertLessEqual(prep_tokens, live_tokens)
