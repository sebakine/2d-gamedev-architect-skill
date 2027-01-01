"""Create a non-destructive 2D game workspace using only Python 3.10+."""
import argparse
import json
from pathlib import Path

SKILL = Path(__file__).resolve().parents[1]
ROOTS = {"godot": "features", "unity": "Assets/Game/Features", "web": "src/features", "bevy": "src/features"}
DOMAINS = ("Movement", "Combat", "Level", "Feedback", "HUD")
LAYERS = ("Domain", "Application", "Adapters")


def initial_state(engine: str) -> str:
    template = (SKILL / "templates/STATE_TEMPLATE.md").read_text(encoding="utf-8")
    return template.replace("Engine=undecided", f"Engine={engine}").replace(
        "Locked=none", "Locked=Engine"
    )


def has_local_js(root: Path) -> bool:
    for sub in ("", "src", "js", "scripts"):
        directory = root / sub if sub else root
        if not directory.is_dir():
            continue
        for entry in directory.iterdir():
            if entry.is_file() and entry.suffix.lower() in {".js", ".mjs", ".ts"}:
                return True
    return False


def validate_engine(root: Path, engine: str) -> None:
    markers = {"godot": "project.godot", "unity": "ProjectSettings/ProjectVersion.txt"}
    detected_any = False
    for detected, marker in markers.items():
        if (root / marker).is_file():
            detected_any = True
            if detected != engine:
                raise ValueError(f"Found {marker}, refusing mixed engines")
    package = root / "package.json"
    if package.is_file():
        if package.resolve() != package:
            raise ValueError("Expected a local package.json")
        try:
            pkg = json.loads(package.read_text(encoding="utf-8-sig"))
        except json.JSONDecodeError:
            pkg = {}
        if isinstance(pkg, dict):
            web = {name for key in ("dependencies", "devDependencies")
                   if isinstance(pkg.get(key), dict) for name in ("phaser", "kaplay")
                   if isinstance(pkg[key].get(name), str)}
            if web:
                detected_any = True
            if len(web) > 1 or (web and engine != "web"):
                raise ValueError("Conflicting game engines in package.json")
    cargo = root / "Cargo.toml"
    if cargo.is_file():
        in_deps = False
        has_bevy = False
        for line in cargo.read_text(encoding="utf-8-sig").splitlines():
            text = line.split("#", 1)[0].strip()
            if text.startswith("[") and text.endswith("]"):
                section = text[1:-1].strip()
                if section in {"dependencies.bevy", "workspace.dependencies.bevy"} or section.endswith(".dependencies.bevy"):
                    has_bevy = True
                    break
                in_deps = section in {"dependencies", "workspace.dependencies"} or section.endswith(".dependencies")
            elif in_deps and text.startswith("bevy") and (len(text) == 4 or text[4] in " \t=."):
                has_bevy = True
                break
        if has_bevy:
            detected_any = True
            if engine != "bevy":
                raise ValueError("Found Cargo.toml with bevy, refusing mixed engines")
    if not detected_any:
        index_html = root / "index.html"
        if index_html.is_file() and index_html.resolve() == index_html:
            html_lower = index_html.read_text(encoding="utf-8-sig", errors="replace").lower()
            if "<canvas" in html_lower and ("<script" in html_lower or has_local_js(root)):
                if engine != "web":
                    raise ValueError("Found index.html HTML5 Canvas game, refusing mixed engines")
    state = root / "docs/STATE.md"
    if state.is_file():
        lines = state.read_text(encoding="utf-8-sig").splitlines()
        engines = [line.partition("=")[2].strip().lower() for line in lines
                   if line.startswith("Engine=")]
        aliases = {"phaser": "web", "kaplay": "web", "godot 4": "godot"}
        normalized = [aliases.get(value, value) for value in engines]
        if normalized not in ([engine], ["undecided"]):
            raise ValueError("Resolve Engine in existing docs/STATE.md before initialization")


def starter_files(engine: str, layered: bool = False) -> dict[str, str]:
    files = {
        "docs/STATE.md": initial_state(engine),
        "docs/GDD.md": "# Game design\n\nDiscovery is open. Co-create options, recommend "
                       "engine and visual direction with evidence, and get user approval before coding.\n",
        "docs/ROADMAP.md": "# Vertical slice\n\n| Week | Status | Acceptance |\n"
                           "|---|---|---|\n| 1 | Discovery | Play through win and loss |\n"
                           "| 2 | Backlog | Verify exported level and visual quality on target hardware |\n",
        "docs/LESSONS.md": (SKILL / "templates/LESSONS_TEMPLATE.md").read_text(encoding="utf-8"),
        f"{ROOTS[engine]}/README.md": "# Gameplay boundaries\n\nKeep deterministic simulation "
        "rules separate from engine input, physics, rendering and HUD. Add layered subdirectories "
        "only when a feature grows.\n",
    }
    if layered:
        files.update({
            "data/dialogues.json": '{"version":1,"nodes":[]}\n',
            "data/quests.csv": "id,kind,requires,dialogue,event,count,reward\n",
            "data/balance.csv": "enemy,hp,raw,armor,interval_s,hits,ttk_s,reward,cost,price,runs\n",
        })
    return files


def initialize(root: Path, engine: str, layered: bool = False) -> int:
    root = root.expanduser().resolve()
    # In a GDA checkout, protect the whole repository and not only the nested skill folder.
    checkout = SKILL.parent.parent
    protected = checkout if (checkout / "runtime-files.txt").is_file() else SKILL
    if root == protected or protected in root.parents:
        raise ValueError("Choose a game directory outside the skill root")
    files = starter_files(engine, layered=layered)
    directories = {Path(name).parent for name in files}
    if layered:
        directories.update(Path(ROOTS[engine], domain, layer)
                           for domain in DOMAINS for layer in LAYERS)
    directories.add(Path({"godot": "test/unit", "unity": "Assets/Tests/EditMode",
                          "web": "tests", "bevy": "tests"}[engine]))
    for relative in [*directories, *map(Path, files)]:
        target = root / relative
        if target.resolve() != target:
            raise ValueError(f"Refusing redirected path {target}")
        for parent in (target, *target.parents):
            if parent == root.parent:
                break
            if parent.exists() and (parent != target or relative in directories):
                if not parent.is_dir():
                    raise ValueError(f"Expected a directory at {parent}")
        if relative.as_posix() in files and target.exists() and not target.is_file():
            raise ValueError(f"Expected a regular file at {target}")
    validate_engine(root, engine)
    for directory in sorted(directories):
        (root / directory).mkdir(parents=True, exist_ok=True)
    created = 0
    for name, content in files.items():
        try:
            with (root / name).open("x", encoding="utf-8", newline="\n") as output:
                output.write(content)
            created += 1
        except FileExistsError:
            continue
    return created


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", required=True, choices=sorted(ROOTS))
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--layered", action="store_true", help="Also create Domain/Application/Adapters folders and data templates")
    args = parser.parse_args()
    try:
        root = args.root.expanduser().resolve()
        count = initialize(root, args.engine, layered=args.layered)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(f"{args.engine} at {root}: created {count} files, preserved existing files.")


if __name__ == "__main__":
    main()
