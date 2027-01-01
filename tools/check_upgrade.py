"""Exercise a locally trusted prior GDA executable in disposable projects."""
import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
CURRENT = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")


def run(binary, root, *args):
    return subprocess.check_output([binary, *args], cwd=root, timeout=30)


def snapshot(root):
    return {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}


def check(ok, message):
    if not ok:
        raise ValueError(message)


def verify(previous, root, host, folder):
    root.mkdir()
    docs = root / "docs"
    docs.mkdir()
    (docs / "GDD.md").write_bytes(b"Original design")
    (docs / "STATE.md").write_bytes((BASE / "skills/2d-gamedev-architect-skill/templates/STATE_TEMPLATE.md").read_bytes())
    original = snapshot(docs)
    dest = root / folder / "2d-gamedev-architect-skill"
    args = ["--host", host]
    run(previous, root, "install", *args)
    (dest / "modules/01-discovery-gdd.md").write_bytes(b"User customization")
    old = snapshot(dest)
    run(CURRENT, root, "update", *args, "--dry-run")
    check(snapshot(dest) == old and not (root / ".gda-backups").exists(), "Dry-run mutated destination")
    run(CURRENT, root, "update", *args)
    backup, = (root / ".gda-backups").iterdir()
    check(snapshot(backup) == old, "Backup contents mismatch")
    expected = {Path(name): (BASE / "skills/2d-gamedev-architect-skill" / name).read_bytes()
                for name in (BASE / "runtime-files.txt").read_text(encoding="utf8").splitlines()}
    check(snapshot(dest) == expected, "Updated files differ from runtime-files.txt")
    run(CURRENT, root, "update", *args)
    check(list((root / ".gda-backups").iterdir()) == [backup], "Repeat update created redundant backup")
    run(CURRENT, root, "uninstall", *args)
    check(not dest.exists(), "Uninstall left skill directory behind")
    backup.rename(dest)
    check(snapshot(dest) == old and snapshot(docs) == original, "Restore or game docs integrity failed")
    print(host, "upgrade, repeat, uninstall and restore passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("previous", type=Path, help="Trusted previous GDA executable")
    prior = parser.parse_args().previous.resolve(strict=True)
    with tempfile.TemporaryDirectory() as tmp:
        home = Path(tmp)
        versions = [run(exe, home, "--version").strip() for exe in (prior, CURRENT)]
        if versions[0] == versions[1]:
            raise SystemExit("Supply a distinct previous release")
        print(*versions)
        for name, path in json.loads((BASE / "adapters/hosts.json").read_text(encoding="utf8")).items():
            verify(prior, home / name, name, path)
