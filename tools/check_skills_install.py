"""Opt-in integration test. Point at an installed skills/bin/cli.mjs. Never use a real game."""
import argparse
import json
import os
import subprocess
import shutil
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "2d-gamedev-architect-skill"
MAX_EXTRACT_BYTES = 128 * 1024 * 1024


def safe_extract(archive_path: Path, dest_dir: Path) -> None:
    dest_root = dest_dir.resolve()
    dest_root.mkdir(parents=True, exist_ok=True)
    total = 0
    with zipfile.ZipFile(archive_path) as z:
        for info in z.infolist():
            if info.is_dir():
                continue
            mode = (info.external_attr >> 16) & 0o170000
            if mode == 0o120000:
                raise ValueError(f"Refusing symlink member in archive: {info.filename}")
            if (
                info.filename.startswith(("/", "\\"))
                or "\\" in info.filename
                or ".." in Path(info.filename).parts
                or ":" in info.filename
            ):
                raise ValueError(f"Unsafe archive member path: {info.filename}")
            target = (dest_root / info.filename).resolve()
            if not target.is_relative_to(dest_root):
                raise ValueError(f"Archive path escapes destination: {info.filename}")
            target.parent.mkdir(parents=True, exist_ok=True)
            with z.open(info) as src, target.open("wb") as dst:
                while chunk := src.read(65536):
                    total += len(chunk)
                    if total > MAX_EXTRACT_BYTES:
                        dst.close()
                        target.unlink(missing_ok=True)
                        raise ValueError("Archive exceeds extraction safety cap")
                    dst.write(chunk)


def probe(cli, revision, slim, agent="codex", working_runtime=False, standalone=None):
    with tempfile.TemporaryDirectory(prefix="GDA á ") as tmp:
        base = Path(tmp).resolve()
        game = base / "OneDrive" / "Juego 2D"
        game.mkdir(parents=True)
        home = base / "home"
        home.mkdir()
        env = {k: os.environ[k] for k in ("PATH", "SystemRoot", "COMSPEC", "PATHEXT") if k in os.environ}
        for key in ("HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "XDG_CONFIG_HOME",
                    "XDG_CACHE_HOME", "TEMP", "TMP", "TMPDIR"):
            env[key] = str(home)
        env.update(DISABLE_TELEMETRY="1", DO_NOT_TRACK="1", CI="1")
        source = base / NAME
        name = NAME
        if standalone:
            name = "gda"
            source = base / "unpacked" / name
            safe_extract(standalone, source.parent)
        elif working_runtime:
            source = ROOT
            slim = True
        else:
            resolved_rev = subprocess.check_output(
                ["git", "rev-parse", "--verify", "--end-of-options", f"{revision}^{{commit}}"],
                cwd=ROOT,
                text=True,
                timeout=15,
            ).strip()
            archive = base / "source.zip"
            subprocess.run(
                ["git", "archive", "--format=zip", "-o", archive, resolved_rev],
                cwd=ROOT,
                check=True,
                timeout=60,
            )
            safe_extract(archive, source)
        # Revisions before the skill moved out of the repository root keep the old layout.
        content = source / "skills" / NAME
        if standalone or not content.is_dir():
            content = source
        runtime = ([p.relative_to(source).as_posix() for p in source.rglob("*") if p.is_file()] if standalone
                   else (source / "runtime-files.txt").read_text(encoding="utf8").splitlines())
        if slim:
            stage = base / "portable" / NAME
            for rel in runtime:
                (stage / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(content / rel, stage / rel)
            source = content = stage
        routes = json.loads((content / "routes.json").read_text(encoding="utf8"))
        if len(routes) != 29 or not set(routes.values()).issubset(runtime):
            raise ValueError("Incomplete routing inventory")
        state = game / "docs/STATE.md"
        state.parent.mkdir()
        state.write_bytes(b"original")
        def run(*args):
            proc = subprocess.run(["node", cli, *args], cwd=game, env=env, capture_output=True, timeout=90)
            if proc.returncode:
                raise RuntimeError((proc.stdout + proc.stderr).decode(errors="replace")[-1200:])
            return proc.stdout

        version = json.loads((cli.parents[1] / "package.json").read_text(encoding="utf8"))["version"]
        if name.encode() not in run("add", source, "--list"):
            raise ValueError("Root skill missing")
        # skills 1.13.1 uses the shared location for Cursor as well.
        dest = game / (".claude" if agent == "claude-code" else ".agents") / "skills" / name

        def install():
            run("add", source, "--skill", name, "--agent", agent, "--copy", "-y")
            files = {p.relative_to(dest).as_posix(): p.read_bytes() for p in dest.rglob("*") if p.is_file()}
            if not files:
                raise ValueError([str(p.relative_to(game)) for p in game.rglob("SKILL.md")])
            return files

        files = install()
        missing = [name for name in runtime if files.get(name) != (content / name).read_bytes()]
        extra = sorted(set(files) - set(runtime))
        print(json.dumps(dict(agent=agent, version=version, files=len(files), bytes=sum(map(len, files.values())),
                              missing=missing, extra=len(extra), folders=sorted({s.split('/')[0] for s in extra}))))
        if missing or ((slim or standalone or content != source) and extra) or install() != files or state.read_bytes() != b"original":
            raise ValueError("Runtime incomplete or repeat install changed the game")
        run("remove", name, "--agent", agent, "-y")
        if state.read_bytes() != b"original" or dest.exists():
            raise ValueError("Uninstall failed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("--revision", default="HEAD")
    parser.add_argument("--slim", action="store_true")
    parser.add_argument("--working-runtime", action="store_true",
                        help="Stage only the working tree runtime allowlist, including uncommitted changes")
    parser.add_argument("--agent", choices=["codex", "claude-code", "cursor", "antigravity"], default="codex")
    parser.add_argument("--standalone", type=Path, help="Check the gda folder of a trusted standalone ZIP")
    args = parser.parse_args()
    if args.standalone and (args.slim or args.working_runtime):
        parser.error("--standalone accepts no staging flags")
    probe(args.cli.resolve(strict=True), args.revision, args.slim, args.agent, args.working_runtime, args.standalone)
