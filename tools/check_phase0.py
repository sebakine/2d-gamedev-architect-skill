"""Read-only checks for distribution boundaries and published metadata."""
import hashlib
import json
import os
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

import yaml

if __package__:
    from . import check_upgrade
else:
    import check_upgrade

ROOT = Path(__file__).resolve().parents[1]
CLAUDE_DIR = ROOT / "plugins/gda"
CLAUDE_PLUGIN_VERSION = "1.5.1"
# Frozen snapshot hashes for the Claude Official Directory local candidate (v1.5.1, Apache-2.0).
FROZEN = {
    "plugins/gda": "e56e530fc6eed73f042875b0d0d0286edbada653087fc71974c897d2d232fdf8",
    ".claude-plugin": "c27768995cba67fa0d0435c18b4091279a55b5f80ec6bad3fe7d6a447c461e19",
}
EXPECTED_HOMEPAGE = "https://sebakine.github.io/2d-gamedev-architect-skill/"
EXPECTED_REPOSITORY = "https://github.com/sebakine/2d-gamedev-architect-skill"
ALLOWED_ROOT_META_URLS = {EXPECTED_HOMEPAGE, EXPECTED_REPOSITORY}
NORMALIZED_PLAIN_PATHS = (
    "docs/REVIEW.md",
    "docs/PROTOTYPE.md",
    "docs/BALANCE.md",
    "docs/BUG.md",
    "templates/PLAYTEST_TEMPLATE.md",
    "docs/SAVES.md",
    "data/runs.csv",
    "docs/LEVEL.md",
    "routes.json",
    "agents/gameplay-engineer.md",
    "templates/REVIEW_PROTOCOL.md",
)

POLICY_REGEX_ALL = [
    ("install/download/pkg/agent word", re.compile(
        r"\b(install\w*|uninstall\w*|reinstall\w*|download\w*|curl|wget|chmod|chown|"
        r"sudo|bash|zsh|fish|powershell|pwsh|npm|npx|yarn|pnpm|bun|pip|pipx|pip3|uv|"
        r"cargo|rustup|brew|homebrew|apt|apt-get|winget|scoop|choco|nuget|dotnet|"
        r"gradle|maven|docker|kubectl|ssh|scp|plugin install|scripts/|playwright|"
        r"subagent\w*|delegate\w*|hooks?)\b", re.I
    )),
    ("scoped npm package", re.compile(r"@[a-z0-9-]+/[a-z0-9-]+", re.I)),
    ("CLI flag", re.compile(r"(?:^|[\s`(])--[a-zA-Z][a-zA-Z0-9_-]*")),
    ("dollar variable/option", re.compile(r"\$")),
    ("HTML entity", re.compile(r"&(?:#\d+|#x[0-9a-fA-F]+|[a-zA-Z]+);")),
    ("dotfile or Claude config", re.compile(
        r"(\.mcp\.json|process\.env|\.env\b|\.gda-index\.json|\.gdarc\.json|CLAUDE\.md|AGENTS\.md|"
        r"settings\.json|hooks?\.json|SessionStart|PreToolUse|PostToolUse|SubagentStop|UserPromptSubmit)\b", re.I
    )),
    ("code TLD-like token", re.compile(
        r"\b[A-Za-z_][A-Za-z0-9_-]*\.(now|new|click|press|top|io|dev|app|ai|gg|sh|run|com|org|net)\b", re.I
    )),
    ("GDA CLI mention", re.compile(
        r"\bgda (next|doctor|analyze|report|slop|mcp|state|frames|graph|watch|validate)\b", re.I
    )),
    ("fenced code block", re.compile(r"```")),
    ("web URL or local IP", re.compile(r"(https?://|127\.0\.0\.1|localhost)", re.I)),
]

POLICY_REGEX_NON_ROOT = [
    ("ccTLD-like script extension (.gd/.rs/.py/.sh)", re.compile(r"\b[A-Za-z_][A-Za-z0-9_-]*\.(gd|rs|py|sh)\b", re.I)),
    ("bare .md ccTLD-like token", re.compile(r"(?<![A-Za-z0-9_./-])[A-Za-z0-9_-]+\.md\b", re.I)),
    ("host:port-like token", re.compile(r"\b[A-Za-z0-9_.-]+:\d+\b")),
    ("at-sign handle or email token", re.compile(r"@[A-Za-z0-9_.-]+")),
    ("angle-bracket path placeholder", re.compile(r"/<[a-z_-]+>/", re.I)),
]


def audit_directory_policy(target: Path = CLAUDE_DIR) -> None:
    violations: list[str] = []
    url_span_re = re.compile(r"https?://[^\s\"'<>)]+", re.I)
    for path in sorted(target.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(target).as_posix()
        is_notice = rel == "NOTICE"
        if not is_notice and path.suffix.lower() not in {".md", ".json"}:
            continue
        is_root_meta = rel in {"README.md", ".claude-plugin/plugin.json"}
        for lineno, line in enumerate(path.read_text(encoding="utf8").splitlines(), 1):
            allowed_spans = (
                [u.span() for u in url_span_re.finditer(line) if u.group(0) in ALLOWED_ROOT_META_URLS]
                if is_root_meta
                else []
            )
            for label, rx in POLICY_REGEX_ALL:
                for m in rx.finditer(line):
                    if is_root_meta and label in {"code TLD-like token", "web URL or local IP"}:
                        if any(s <= m.start() and m.end() <= e for s, e in allowed_spans):
                            continue
                    violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
            if not is_root_meta:
                for label, rx in POLICY_REGEX_NON_ROOT:
                    for m in rx.finditer(line):
                        violations.append(f"{rel}:{lineno} [{label}] -> {m.group(0)!r}")
    if violations:
        raise ValueError("Claude Directory policy violations found:\n" + "\n".join(violations))


def audit_claude_plugin_integrity(root: Path = ROOT) -> None:
    claude_dir = root / "plugins/gda"
    check(not (root / ".claude-plugin/plugin.json").exists(), "Orphan root .claude-plugin/plugin.json must not exist")
    marketplace = json.loads((root / ".claude-plugin/marketplace.json").read_text(encoding="utf8"))
    plugin_meta = json.loads((claude_dir / ".claude-plugin/plugin.json").read_text(encoding="utf8"))
    check(marketplace["metadata"]["version"] == CLAUDE_PLUGIN_VERSION, "Marketplace metadata version mismatch")
    check(marketplace.get("owner", {}).get("url") == EXPECTED_REPOSITORY, "Marketplace owner.url mismatch")
    check(len(marketplace.get("plugins", [])) == 1, "Marketplace must declare exactly one gda plugin entry")
    entry = marketplace["plugins"][0]
    check(entry.get("source") == "./plugins/gda", "Marketplace plugin source mismatch")
    check(entry.get("name") == plugin_meta.get("name") == "gda", "Plugin name mismatch")
    check(entry.get("description") == plugin_meta.get("description"), "Marketplace/plugin description mismatch")
    for name, meta in (("marketplace.json", entry), ("plugins/gda/.claude-plugin/plugin.json", plugin_meta)):
        check(meta["version"] == CLAUDE_PLUGIN_VERSION, f"{name} version mismatch")
        check(meta.get("license") == "Apache-2.0", f"{name} license mismatch")
        check(meta.get("homepage") == EXPECTED_HOMEPAGE, f"{name} unexpected homepage")
        check(meta.get("repository") == EXPECTED_REPOSITORY, f"{name} unexpected repository")
    plugin_license = (claude_dir / "LICENSE").read_bytes().replace(b"\r\n", b"\n")
    root_license = (root / "LICENSE").read_bytes().replace(b"\r\n", b"\n")
    check(plugin_license == root_license, "plugins/gda/LICENSE must match verbatim Apache-2.0 root LICENSE")
    check((claude_dir / "NOTICE").is_file(), "plugins/gda/NOTICE missing")
    skill_root = claude_dir / "skills/gda"
    skill_routes = json.loads((skill_root / "routes.json").read_text(encoding="utf8"))
    root_routes = json.loads((root / "skills/2d-gamedev-architect-skill/routes.json").read_text(encoding="utf8"))
    check(set(skill_routes) == set(root_routes) and len(skill_routes) == 29, "Plugin route set mismatch")
    skill_md = (skill_root / "SKILL.md").read_text(encoding="utf8")
    for cmd, mod_rel in skill_routes.items():
        check((skill_root / mod_rel).is_file(), f"Missing plugin module for {cmd}: {mod_rel}")
        check(re.search(rf"(?<!\S){re.escape(cmd)}(?!\S)", skill_md) is not None, f"Route {cmd} missing from plugins/gda/skills/gda/SKILL.md")
    root_agents = {p.name for p in (claude_dir / "agents").glob("*.md")}
    skill_agents = {p.name for p in (skill_root / "agents").glob("*.md")}
    check(len(root_agents) == 12 and root_agents == skill_agents, "Plugin agent parity mismatch")
    for agent_name in sorted(root_agents):
        root_bytes = (claude_dir / "agents" / agent_name).read_bytes().replace(b"\r\n", b"\n")
        skill_bytes = (skill_root / "agents" / agent_name).read_bytes().replace(b"\r\n", b"\n")
        check(root_bytes == skill_bytes, f"Agent content drift between root and skill copy: {agent_name}")
        agent_text = root_bytes.decode("utf8")
        parts = agent_text.split("---", 2)
        check(agent_text.startswith("---") and len(parts) == 3, f"Invalid frontmatter in {agent_name}")
        fm = yaml.safe_load(parts[1])
        check(isinstance(fm, dict) and fm.get("name") == Path(agent_name).stem and bool(fm.get("description")), f"Malformed agent metadata in {agent_name}")
    engines = {p.parent.name for p in (skill_root / "engines").glob("*/GUIDE.md")}
    genres = {p.parent.name for p in (skill_root / "genres").glob("*/GUIDE.md")}
    templates = {p.name for p in (skill_root / "templates").glob("*.md")}
    check(len(engines) == 5, f"Expected 5 plugin engines, found {len(engines)}")
    check(len(genres) == 13 and "boomer-shooter-25d" in genres, f"Expected 13 plugin genres incl. boomer-shooter-25d, found {len(genres)}")
    check(len(templates) == 7, f"Expected 7 plugin templates, found {len(templates)}")
    link_re = re.compile(r"\[[^\]]+\]\(([^)]+)\)")
    claude_resolved = claude_dir.resolve()
    for md_path in sorted(claude_dir.rglob("*.md")):
        md_text = md_path.read_text(encoding="utf8")
        for href in link_re.findall(md_text):
            if href.startswith(("http://", "https://", "#")):
                continue
            target = (md_path.parent / href.split("#")[0]).resolve()
            check(target.exists() and target.is_relative_to(claude_resolved), f"Invalid relative link in {md_path.relative_to(root).as_posix()}: {href}")
        if md_path.is_relative_to(skill_root):
            for plain_ref in NORMALIZED_PLAIN_PATHS:
                check(f"`{plain_ref}`" not in md_text, f"Backticked path {plain_ref} found in {md_path.relative_to(root).as_posix()}")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def text(path):
    return (ROOT / path).read_text(encoding="utf8")


def fingerprint(root, folder):
    result = hashlib.sha256()
    paths = (p for p in (root / folder).rglob("*") if p.is_file())
    for name in sorted(p.relative_to(root).as_posix() for p in paths):
        path = root / name
        check(not path.is_symlink(), f"Unexpected link in frozen package: {name}")
        data = path.read_bytes()
        if path.suffix != ".png":
            data = data.replace(b"\r\n", b"\n")
        result.update(name.encode() + b"\0" + hashlib.sha256(data).digest())
    return result.hexdigest()


def check_sources():
    for folder, expected in FROZEN.items():
        check(fingerprint(ROOT, folder) == expected, f"Frozen Claude snapshot changed: {folder}")
    audit_directory_policy()
    audit_claude_plugin_integrity()
    check(CLAUDE_PLUGIN_VERSION == "1.5.1", "Review the Claude version separately")
    version = re.search(r'^version = "([^"]+)"', text("Cargo.toml"), re.M)[1]
    check('license = "Apache-2.0"' in text("Cargo.toml"), "Cargo.toml license mismatch")
    check(f'version = "{version}"' in text("pyproject.toml"), "Python version mismatch")
    check('license = "Apache-2.0"' in text("pyproject.toml"), "pyproject.toml license mismatch")
    check("Apache License" in text("LICENSE") and "Version 2.0" in text("LICENSE"), "LICENSE must be Apache-2.0")
    check("Apache License, Version 2.0" in text("NOTICE"), "NOTICE missing Apache-2.0 header")
    check("NOTICE" in text("runtime-files.txt").splitlines(), "NOTICE missing from runtime-files.txt")
    check('license "Apache-2.0"' in text("packaging/homebrew/gda.rb.tmpl"), "Homebrew license mismatch")
    check('"license": "Apache-2.0"' in text("packaging/scoop/gda.json.tmpl"), "Scoop license mismatch")
    roles = {p.stem for p in (ROOT / "skills/2d-gamedev-architect-skill/agents").glob("*.md")}
    routes = json.loads(text("skills/2d-gamedev-architect-skill/routes.json"))
    check(len(roles) == 12 and len(routes) == 29, "Review published role and route counts")
    for path in ("plugin.json", "gemini-extension.json", ".agents/plugins/marketplace.json"):
        manifest = json.loads(text(path))
        if "plugins" in manifest:
            check(manifest["metadata"]["version"] == version, path)
            manifest = manifest["plugins"][0]
        check(manifest["version"] == version, path)
        check("Bevy" in manifest["description"], path)
        check(manifest.get("license") == "Apache-2.0", f"License mismatch in {path}")
    check(f"{len(roles)} specialist roles" in text("plugin.json"), "Stale role count")
    check("Bevy" in text("skills/2d-gamedev-architect-skill/SKILL.md").split("---")[1], "Missing Bevy discovery text")
    if re.fullmatch(r"\d+\.\d+\.\d+", version):
        for doc in ("README.md", "README.es.md", "docs/action.md"):
            pins = re.findall(r"uses: sebakine/2d-gamedev-architect-skill@(v[\w.-]+)", text(doc))
            check(set(pins) == {"v" + version}, f"Missing or stale GitHub Action version in {doc}")
    action = yaml.safe_load(text("action.yml"))
    steps = action["runs"]["steps"]
    expected = {"${{ inputs." + key + " }}" for key in action["inputs"]}
    check(set(steps[-1]["env"].values()) == expected, "Missing action input binding")
    for step in steps:
        check("inputs." not in step.get("run", ""), "Inline action input")
        if "uses" in step:
            check(re.fullmatch(r"[^@]+@[0-9a-f]{40}", step["uses"]), "Unpinned composite step")
    for path in (ROOT / ".github/workflows").glob("*.yml"):
        workflow = yaml.safe_load(text(path))
        for job in workflow["jobs"].values():
            for step in [job, *job.get("steps", [])]:
                action = step.get("uses", "")
                if action and not action.startswith("./"):
                    check(re.fullmatch(r"[^@]+@[0-9a-f]{40}", action), f"Unpinned {action}")
    return version, roles, routes


def check_runtime(version, roles, routes):
    binary = ROOT / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
    check(subprocess.check_output([binary, "--version"], text=True, timeout=15).strip() == f"gda {version}", "CLI version")
    # Exercise the existing installer twice in isolated, disposable games.
    with tempfile.TemporaryDirectory() as tmp:
        for host, destination in json.loads(text("adapters/hosts.json")).items():
            check_upgrade.verify(binary, Path(tmp) / ("Juego á 東京 " + host), host, destination)
    for kind, count in (("tools", 9), ("resources", 70), ("prompts", len(routes))):
        request = {"jsonrpc": "2.0", "id": 1, "method": kind + "/list", "params": {}}
        raw = subprocess.check_output([binary, "mcp"], cwd=ROOT, timeout=15,
                                      input=(json.dumps(request) + "\n").encode())
        items = json.loads(raw)["result"][kind]
        check(len(items) == count, f"MCP {kind} count changed")
        if kind == "prompts":
            check({"/" + item["name"] for item in items} == set(routes), "MCP routes differ")
    for doc in ("README.md", "README.es.md", "docs/cli.md"):
        source = text(doc)
        check(
            re.search(r"9 (tools|herramientas|MCP tools)", source)
            and re.search(r"70 (resources|recursos)", source)
            and re.search(r"\b29\s+(?:phase\s+)?(?:prompts|routes|rutas|phases|fases|single-phase routes)", source, re.I),
            doc,
        )
    expected = {"skills/gda/SKILL.md"} | {f"skills/gda-{role}/SKILL.md" for role in roles}
    for host in ("claude", "codex", "cursor", "antigravity"):
        with zipfile.ZipFile(ROOT / f"dist/plugins/gda-plugin-{host}.zip") as archive:
            check(archive.testzip() is None, f"Corrupt ZIP for {host}")
            manifests = [n for n in archive.namelist() if n.endswith("plugin.json")]
            check(len(manifests) == 1 and json.loads(archive.read(manifests[0]))["version"] == version, host)
            check({n for n in archive.namelist() if n.endswith("/SKILL.md")} == expected, host)
            for module in routes.values():
                archive.getinfo("skills/gda/" + module)


if __name__ == "__main__":
    check_runtime(*check_sources())
    print("Frozen Claude snapshot, manifests, workflow pins, MCP and four local plugin ZIPs passed")
