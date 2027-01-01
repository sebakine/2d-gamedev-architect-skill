"""End-to-end clean-extraction smoke tests for Phase 2 private distribution candidates."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
import zipfile

BASE = Path(__file__).resolve().parents[1]
CANDIDATE = BASE / "dist/candidate"
MANIFEST_PATH = CANDIDATE / "candidate-manifest.json"
ROUTES = json.loads((BASE / "skills/2d-gamedev-architect-skill/routes.json").read_text(encoding="utf8"))
ROLES = sorted(p.stem for p in (BASE / "skills/2d-gamedev-architect-skill/agents").glob("*.md"))
HOST_MANIFESTS = {
    "claude": ".claude-plugin/plugin.json",
    "cursor": ".cursor-plugin/plugin.json",
    "codex": "plugin.json",
    "antigravity": "plugin.json",
}


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


@unittest.skipUnless(MANIFEST_PATH.is_file(), "Build the Phase 2 candidate first via tools/package_candidate.py")
class DistributionCandidate(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="gda phase2 ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf8"))

    def test_candidate_checksums_manifest_and_packaging_hygiene(self):
        self.assertEqual(self.manifest["status"], "private_local_candidate")
        self.assertFalse(self.manifest["published"])
        self.assertEqual(self.manifest["frozen_claude_directory_version"], "1.5.1")

        sums = (CANDIDATE / "SHA256SUMS.txt").read_text(encoding="utf8").splitlines()
        parsed_sums = {}
        for row in sums:
            expected_hash, filename = row.split("  ", 1)
            target = CANDIDATE / filename
            self.assertTrue(target.is_file(), f"Missing artifact listed in SHA256SUMS.txt: {filename}")
            self.assertEqual(sha256_file(target), expected_hash, f"Hash mismatch for {filename}")
            parsed_sums[filename] = expected_hash

        manifest_files = {item["name"]: item for item in self.manifest["artifacts"]}
        self.assertEqual(set(manifest_files), set(parsed_sums))
        for name, item in manifest_files.items():
            self.assertEqual(item["sha256"], parsed_sums[name])
            self.assertEqual(item["bytes"], (CANDIDATE / name).stat().st_size)

        # Ensure zero broken static placeholders remain under packaging/ or dist/candidate/
        for folder in (BASE / "packaging", CANDIDATE):
            for path in folder.rglob("*"):
                if path.is_file() and path.suffix in {".json", ".rb", ".txt", ".md"}:
                    text = path.read_text(encoding="utf8")
                    self.assertNotIn("REPLACE_WITH_", text, f"Placeholder left in {path}")
        self.assertFalse((BASE / "packaging/scoop/gda.json").exists())
        self.assertFalse((BASE / "packaging/homebrew/gda.rb").exists())

        host = self.manifest["built_on"]["rustc_host"]
        if host == "x86_64-pc-windows-msvc":
            scoop_path = CANDIDATE / "scoop-gda.local.json"
            self.assertTrue(scoop_path.is_file())
            scoop = json.loads(scoop_path.read_text(encoding="utf8"))
            win_zip = f"gda-{host}.zip"
            self.assertTrue(scoop["architecture"]["64bit"]["url"].endswith("/" + win_zip))
            self.assertEqual(scoop["architecture"]["64bit"]["hash"], parsed_sums[win_zip])

    def test_version_matrix_in_every_archive(self):
        name = "docs/VERSION-SUPPORT.md"
        for artifact in self.manifest["artifacts"]:
            prefix = {"host-plugin": "skills/gda/", "standalone-skills": "gda/", "cli-archive": ""}[artifact["kind"]]
            with self.subTest(artifact=artifact["name"]), zipfile.ZipFile(CANDIDATE / artifact["name"]) as archive:
                self.assertEqual(archive.read(prefix + name), (BASE / "skills/2d-gamedev-architect-skill" / name).read_bytes())

    def test_plugin_zips_clean_extract_and_validate(self):
        expected_skill_dirs = {"gda"} | {f"gda-{role}" for role in ROLES}
        for host, manifest_rel in HOST_MANIFESTS.items():
            archive_path = CANDIDATE / f"gda-plugin-{host}.zip"
            dest = self.root / f"plugin-{host}"
            with zipfile.ZipFile(archive_path) as zf:
                self.assertIsNone(zf.testzip())
                zf.extractall(dest)

            manifest = json.loads((dest / manifest_rel).read_text(encoding="utf8"))
            self.assertEqual(manifest["name"], "gda")
            self.assertEqual(manifest["version"], self.manifest["current_cli_version"])
            self.assertEqual(manifest["license"], "Apache-2.0")
            self.assertIn("Bevy", manifest["description"])
            self.assertIn("12 specialist roles", manifest["description"])
            self.assertTrue((dest / "assets/icon.svg").is_file())
            self.assertTrue((dest / "LICENSE").is_file())
            self.assertTrue((dest / "NOTICE").is_file())
            self.assertTrue((dest / "README.md").is_file())

            # No double-nested skills/skills directory
            self.assertFalse((dest / "skills/skills").exists())
            actual_skill_dirs = {p.name for p in (dest / "skills").iterdir() if p.is_dir()}
            self.assertEqual(actual_skill_dirs, expected_skill_dirs)

            # Every route and every specialist relative pointer resolves inside extracted tree
            router_dir = dest / "skills/gda"
            self.assertTrue((router_dir / "SKILL.md").is_file())
            for route, mod_rel in ROUTES.items():
                self.assertTrue((router_dir / mod_rel).is_file(), f"{host} missing {route} -> {mod_rel}")
            for role in ROLES:
                spec_dir = dest / "skills" / f"gda-{role}"
                spec_text = (spec_dir / "SKILL.md").read_text(encoding="utf8")
                self.assertIn("../gda/SKILL.md", spec_text)
                self.assertIn(f"../gda/agents/{role}.md", spec_text)
                self.assertTrue((spec_dir / ".." / "gda" / "agents" / f"{role}.md").resolve().is_file())

        claude_bin = shutil.which("claude")
        if claude_bin:
            proc = subprocess.run(
                [claude_bin, "plugin", "validate", str(self.root / "plugin-claude")],
                capture_output=True,
                text=True,
                encoding="utf8",
                errors="replace",
                timeout=30,
            )
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_standalone_skills_zip_direct_host_extraction(self):
        archive_path = CANDIDATE / "gda-skills-standalone.zip"
        host_dirs = json.loads((BASE / "adapters/hosts.json").read_text(encoding="utf8"))
        expected_skill_dirs = {"gda"} | {f"gda-{role}" for role in ROLES}

        for host, rel_dest in host_dirs.items():
            game = self.root / f"game-{host}"
            dest = game / rel_dest
            dest.mkdir(parents=True)
            with zipfile.ZipFile(archive_path) as zf:
                self.assertIsNone(zf.testzip())
                zf.extractall(dest)

            # Direct extraction must place gda/SKILL.md directly inside dest (never dest/skills/gda/SKILL.md)
            self.assertFalse((dest / "skills").exists(), f"Nested skills/ wrapper leaked for {host}")
            self.assertFalse((dest / "plugin.json").exists(), f"Plugin manifest leaked into standalone zip for {host}")
            self.assertTrue((dest / "gda/SKILL.md").is_file())
            actual_dirs = {p.name for p in dest.iterdir() if p.is_dir()}
            self.assertEqual(actual_dirs, expected_skill_dirs)
            for mod_rel in ROUTES.values():
                self.assertTrue((dest / "gda" / mod_rel).is_file())
            for role in ROLES:
                spec_dir = dest / f"gda-{role}"
                self.assertTrue((spec_dir / "SKILL.md").is_file())
                self.assertTrue((spec_dir / ".." / "gda" / "agents" / f"{role}.md").resolve().is_file())

    def test_cli_archive_clean_isolated_smoke(self):
        host = self.manifest["built_on"]["rustc_host"]
        archive_path = CANDIDATE / f"gda-{host}.zip"
        extract_dir = self.root / "cli-unpacked"
        with zipfile.ZipFile(archive_path) as zf:
            self.assertIsNone(zf.testzip())
            zf.extractall(extract_dir)

        exe_name = "gda.exe" if "windows" in host else "gda"
        binary = extract_dir / exe_name
        self.assertTrue(binary.is_file())
        if os.name != "nt":
            binary.chmod(0o755)

        for doc in ("LICENSE", "NOTICE", "CLI.md", "REVIEW_PROTOCOL.md", "plugins.md", "performance.md"):
            self.assertTrue((extract_dir / doc).is_file(), f"Missing bundled doc {doc}")
        for crate in ("serde_json", "syn", "proc-macro2"):
            licenses = list((extract_dir / "licenses" / crate).glob("LICENSE*"))
            self.assertTrue(licenses, f"Missing third-party license notice for {crate}")

        # Exercise extracted binary from an isolated game directory with zero repo access
        game = self.root / "isolated-game"
        game.mkdir()
        (game / "Cargo.toml").write_text('[package]\nname = "demo"\nversion = "0.1.0"\n[dependencies]\nbevy = "0.15"\n', encoding="utf8")
        (game / "src").mkdir()
        (game / "src/main.rs").write_text("mod player;\nfn main() {}\n", encoding="utf8")
        (game / "src/player.rs").write_text("pub struct Player;\n", encoding="utf8")

        def run_cli(*args, code=0):
            p = subprocess.run([str(binary), *args], cwd=game, capture_output=True, text=True, timeout=20)
            self.assertEqual(p.returncode, code, (args, p.stdout, p.stderr))
            return p.stdout

        self.assertEqual(run_cli("--version").strip(), f"gda {self.manifest['current_cli_version']}")
        self.assertEqual(len(run_cli("routes").splitlines()), len(ROUTES))
        run_cli("state", "init")
        run_cli("state", "set", "Engine=bevy")
        self.assertTrue(json.loads(run_cli("validate", "--json"))["ok"])
        analyze = json.loads(run_cli("analyze", "--strict", "--json"))
        self.assertEqual(analyze["coverage"]["by_extension"], {"rs": 2})
        self.assertEqual(analyze["findings"], [])
        slop = json.loads(run_cli("slop", "--strict", "--json"))
        self.assertEqual(slop["findings"], [])

        # MCP JSON-RPC smoke test on extracted standalone binary
        reqs = [
            {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}},
            {"jsonrpc": "2.0", "id": 2, "method": "resources/list", "params": {}},
            {"jsonrpc": "2.0", "id": 3, "method": "prompts/list", "params": {}},
        ]
        mcp_out = subprocess.check_output(
            [str(binary), "mcp"],
            cwd=game,
            input="".join(json.dumps(r) + "\n" for r in reqs).encode(),
            timeout=20,
        )
        responses = [json.loads(line) for line in mcp_out.splitlines()]
        self.assertEqual(len(responses[0]["result"]["tools"]), 9)
        self.assertEqual(len(responses[1]["result"]["resources"]), 70)
        self.assertEqual(len(responses[2]["result"]["prompts"]), len(ROUTES))

        # Clean install/update/uninstall smoke tests for windsurf and cursor
        for host_name, dest_rel in (("windsurf", ".windsurf/skills"), ("cursor", ".cursor/skills")):
            run_cli("install", "--host", host_name, "--root", ".")
            self.assertTrue((game / dest_rel / "2d-gamedev-architect-skill/SKILL.md").is_file())
            run_cli("update", "--host", host_name, "--root", ".")
            run_cli("uninstall", "--host", host_name, "--root", ".")
            self.assertFalse((game / dest_rel / "2d-gamedev-architect-skill").exists())
