"""Composite action driver. Pass paths as arguments and defer policy failures."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BASE = Path(__file__).resolve().parents[1]


def output(key, value):
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf8") as stream:
        print(f"{key}={value}", file=stream)


def fingerprint():
    digest = hashlib.sha256(subprocess.check_output(["rustc", "-vV"], cwd=BASE, timeout=15))
    files = ["Cargo.toml", "Cargo.lock", "build.rs", "runtime-files.txt", "adapters/hosts.json"]
    files.extend("skills/2d-gamedev-architect-skill/" + name
                 for name in (BASE / "runtime-files.txt").read_text(encoding="utf8").splitlines())
    files.extend(p.relative_to(BASE).as_posix() for p in (BASE / "src").rglob("*.rs"))
    for name in sorted(files):
        digest.update(name.encode() + b"\0" + hashlib.sha256((BASE / name).read_bytes()).digest())
    output("digest", digest.hexdigest())


def flag(key, default=None):
    raw = os.environ.get(key, default)
    if raw is None:
        raise ValueError(f"{key} is required")
    value = raw.strip().lower()
    if value not in ("true", "false"):
        raise ValueError(f"{key} requires true or false")
    return value == "true"


def workspace_path(value):
    if not isinstance(value, str) or not value.strip():
        raise ValueError("Expected a non-empty path")
    workspace = Path(os.environ["GITHUB_WORKSPACE"]).resolve()
    raw = Path(value)
    path = (raw if raw.is_absolute() else workspace / raw).resolve()
    if not path.is_relative_to(workspace):
        raise ValueError("Action paths must stay inside GITHUB_WORKSPACE")
    return path


def reviews(value):
    workspace = Path(os.environ["GITHUB_WORKSPACE"]).resolve()
    if value.startswith("["):
        items = json.loads(value)
    elif "\n" in value:
        items = [s.strip() for s in value.splitlines() if s.strip()]
    elif (workspace / value).is_file():
        items = [value]
    else:
        items = value.split()
    if not isinstance(items, list) or not items:
        raise ValueError("Expected at least one review path")
    return [workspace_path(item) for item in items]


def save_report(data, paths):
    dest = workspace_path(os.environ["GDA_SARIF"])
    if dest in paths or not dest.name.lower().endswith((".sarif", ".sarif.json")):
        raise ValueError("Use a separate .sarif output file")
    dest.parent.mkdir(parents=True, exist_ok=True)
    file = tempfile.NamedTemporaryFile(dir=dest.parent, delete=False)
    tmp = Path(file.name)
    try:
        with file:
            file.write(data)
        tmp.replace(dest)
    finally:
        tmp.unlink(missing_ok=True)


def checks():
    binary = Path(os.environ["RUNNER_TEMP"]) / "gda-target/release" / ("gda.exe" if os.name == "nt" else "gda")
    root = workspace_path(os.environ["GDA_ROOT"])
    commands = [("validate" if flag("GDA_VALIDATE") else "doctor", [root, "--json"])]
    args = [root, "--json"]
    if flag("GDA_INDEX"):
        args.append("--index")
    if flag("GDA_STRICT"):
        args.append("--strict")
    commands.append(("analyze", args))
    if flag("GDA_SLOP"):
        commands.append(("slop", [root, "--strict", "--json"]))
    if flag("GDA_ASSETS", "false"):
        asset_args = [root, "--json"]
        if flag("GDA_ASSETS_STRICT", "false"):
            asset_args.append("--strict")
        commands.append(("assets", asset_args))
    if flag("GDA_AUDIO", "false"):
        audio_args = [root, "--json"]
        if flag("GDA_AUDIO_STRICT", "false"):
            audio_args.append("--strict")
        commands.append(("audio", audio_args))
    review = os.environ["GDA_REVIEWS"].strip()
    if review:
        commands.append(("report", []))

    status = 0
    for name, args in commands:
        try:
            if name == "report":
                paths = reviews(review)
                args = [*paths, "--sarif"]
            proc = subprocess.run([binary, name, *args], capture_output=True, timeout=300)
            if proc.returncode not in (0, 1):
                raise ValueError(proc.stderr.decode(errors="replace").strip() or "CLI failed")
            data = json.loads(proc.stdout)
            if name == "report":
                save_report(proc.stdout, paths)
            else:
                print(json.dumps(data))
                if name in ("analyze", "slop", "assets", "audio"):
                    out_key = {
                        "analyze": "findings",
                        "slop": "slop-findings",
                        "assets": "assets-findings",
                        "audio": "audio-findings",
                    }[name]
                    output(out_key, len(data["findings"]))
            status = max(status, proc.returncode)
        except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
            print(f"GDA {name} failed: {str(error)!r}", file=sys.stderr)
            status = 2
    return status


if __name__ == "__main__":
    if sys.argv[1:] == ["fingerprint"]:
        fingerprint()
    elif sys.argv[1:] == ["check"]:
        sys.exit(checks())
    else:
        sys.exit("Expected fingerprint or check")
