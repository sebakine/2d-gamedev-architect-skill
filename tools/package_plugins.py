"""Build deterministic local plugin and standalone skill archives without publishing."""
import json
import re
import shutil
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/2d-gamedev-architect-skill"
ZIP_EPOCH = (2026, 1, 1, 0, 0, 0)
HOSTS = {
    "claude": (".claude-plugin/plugin.json", None),
    "cursor": (".cursor-plugin/plugin.json", None),
    "codex": ("plugin.json", "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json"),
    "antigravity": ("plugin.json", "https://antigravity.google/schemas/v1/plugin.json"),
}
ROLES = {
    "game-designer": ("/pitch", "scope a game idea and its core loop"),
    "producer": ("/plan", "plan the next playable milestone"),
    "gameplay-engineer": ("/arch", "review gameplay components and physics"),
    "technical-artist": ("/art", "define sprites, palettes, import, and visual readability settings"),
    "level-designer": ("/level", "design a playable level and retry flow"),
    "narrative-designer": ("/narrative", "design dialogue and quest data"),
    "qa-engineer": ("/qa", "plan regression checks and record evidence"),
    "performance-engineer": ("/optimize", "investigate frame pacing on target hardware"),
    "sound-designer": ("/art", "design adaptive audio buses, SFX variation, and loudness budgets"),
    "shader-vfx-artist": ("/juice", "craft 2D/2.5D shaders, hit-flash, particles, and lighting budgets"),
    "systems-designer": ("/balance", "model progression curves, economies, and combat math"),
    "ui-ux-designer": ("/ui", "design HUD hierarchy, gamepad focus, accessibility, and safe areas"),
}


def populate_skills(skills_root: Path) -> None:
    skill = skills_root / "gda"
    for name in (ROOT / "runtime-files.txt").read_text(encoding="utf8").splitlines():
        dst = skill / name
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SKILL / name, dst)
    router = skill / "SKILL.md"
    router.write_text(
        router.read_text(encoding="utf8").replace(
            "name: 2d-gamedev-architect-skill", "name: gda", 1
        ),
        encoding="utf8",
        newline="\n",
    )
    for role, (phase, task) in ROLES.items():
        assert (skill / "agents" / (role + ".md")).is_file()
        name = "gda-" + role
        folder = skills_root / name
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "SKILL.md").write_text(
            f"""---
name: {name}
description: Use this GDA specialist to {task}.
---

Read ../gda/SKILL.md relative to this file. Follow its state protocol and prerequisite
checks before opening a phase. Use the {role} profile at ../gda/agents/{role}.md
and default to {phase} unless the user specifies a route. Resolve all resources
from ../gda/. Apply only that role and one phase. Preserve the requested task.
""",
            encoding="utf8",
            newline="\n",
        )


def write_deterministic_zip(source_dir: Path, archive_path: Path) -> None:
    archive_path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(archive_path, "w", zipfile.ZIP_DEFLATED) as archive:
        files = sorted(
            (p for p in source_dir.rglob("*") if p.is_file()),
            key=lambda p: p.relative_to(source_dir).as_posix(),
        )
        for path in files:
            rel = path.relative_to(source_dir).as_posix()
            info = zipfile.ZipInfo(rel, date_time=ZIP_EPOCH)
            info.create_system = 3
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = (0o100000 | 0o644) << 16
            data = path.read_bytes()
            if path.suffix.lower() in {".md", ".json", ".svg", ".txt", ".py"} or path.name in {"LICENSE", "NOTICE"}:
                data = data.replace(b"\r\n", b"\n")
            archive.writestr(info, data)


def build(host: str, target: Path) -> None:
    manifest, schema = HOSTS[host]
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf8"), re.M)[1]
    metadata = dict(
        name="gda",
        version=version,
        author={"name": "sebakine"},
        description=(
            "Plan, architect, review, and test 2D and 2.5D games in Godot 4, Unity, "
            "Phaser, KAPLAY, and Bevy with 12 specialist roles."
        ),
        license="Apache-2.0",
        homepage="https://sebakine.github.io/2d-gamedev-architect-skill/",
    )
    if schema:
        metadata["$schema"] = schema
    if host == "antigravity":
        metadata["displayName"] = "GDA — GameDev Architect"
        metadata["suggestedPrompts"] = [
            "Use GDA /pitch to scope a 2-week playable Godot 4 platformer level.",
            "Use GDA /doctor to diagnose my existing 2D game before changing code.",
            "Use GDA /arch to decouple input, physics, UI, and audio in my player controller.",
        ]
    path = target / manifest
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf8", newline="\n")
    (target / "assets").mkdir()
    shutil.copyfile(ROOT / "assets/branding/gda.svg", target / "assets/icon.svg")
    populate_skills(target / "skills")
    shutil.copyfile(ROOT / "LICENSE", target / "LICENSE")
    shutil.copyfile(ROOT / "NOTICE", target / "NOTICE")
    shutil.copyfile(ROOT / "docs/plugins.md", target / "README.md")


def build_standalone_skills(target: Path) -> None:
    populate_skills(target)


if __name__ == "__main__":
    out = ROOT / "dist/plugins"
    out.mkdir(parents=True, exist_ok=True)
    for key in HOSTS:
        with tempfile.TemporaryDirectory() as folder:
            build(key, Path(folder))
            write_deterministic_zip(Path(folder), out / f"gda-plugin-{key}.zip")
    with tempfile.TemporaryDirectory() as folder:
        build_standalone_skills(Path(folder))
        write_deterministic_zip(Path(folder), out / "gda-skills-standalone.zip")
