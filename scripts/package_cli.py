"""Create a deterministic OS-specific CLI archive from a tested release build."""
import argparse
from collections import Counter
import hashlib
import json
import re
import subprocess
import zipfile
from pathlib import Path

ZIP_EPOCH = (2026, 1, 1, 0, 0, 0)


def write_bytes(archive: zipfile.ZipFile, name: str, data: bytes, mode: int = 0o644) -> None:
    info = zipfile.ZipInfo(name, date_time=ZIP_EPOCH)
    info.create_system = 3
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = (0o100000 | mode) << 16
    archive.writestr(info, data)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Target triple (defaults to host rustc triple)")
    args = parser.parse_args()

    host = next(
        line.split()[1]
        for line in subprocess.check_output(["rustc", "-vV"], text=True, timeout=15).splitlines()
        if line.startswith("host:")
    )
    target = args.target or host
    if not re.fullmatch(r"[A-Za-z0-9_-]+", target):
        raise ValueError(f"Invalid target triple: {target!r}")
    exe = "gda.exe" if "windows" in target else "gda"
    binary = (Path("target") / target / "release" / exe) if args.target else (Path("target/release") / exe)
    if not binary.is_file():
        raise FileNotFoundError(f"Missing release binary: {binary}")
    if target == host:
        subprocess.run([str(binary), "--version"], check=True, timeout=15)
    packages = json.loads(
        subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], timeout=60)
    )["packages"]
    Path("dist").mkdir(exist_ok=True)
    out = Path(f"dist/gda-{target}.zip")
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
        write_bytes(archive, exe, binary.read_bytes(), 0o755)
        write_bytes(archive, "LICENSE", Path("LICENSE").read_bytes())
        write_bytes(archive, "NOTICE", Path("NOTICE").read_bytes())
        write_bytes(archive, "REVIEW_PROTOCOL.md", Path("skills/2d-gamedev-architect-skill/templates/REVIEW_PROTOCOL.md").read_bytes())
        write_bytes(archive, "docs/VERSION-SUPPORT.md", Path("skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md").read_bytes())
        write_bytes(archive, "plugins.md", Path("docs/plugins.md").read_bytes())
        write_bytes(archive, "performance.md", Path("docs/performance.md").read_bytes())
        cli_doc = Path("docs/cli.md").read_text(encoding="utf8").replace(
            "../skills/2d-gamedev-architect-skill/templates/REVIEW_PROTOCOL.md", "REVIEW_PROTOCOL.md"
        )
        write_bytes(archive, "CLI.md", cli_doc.encode("utf8"))
        counts = Counter(p["name"] for p in packages)
        for package in sorted(packages, key=lambda item: (item["name"], item["version"])):
            if package["name"] == "gda":
                continue
            folder = package["name"]
            if counts[folder] > 1:
                folder += "-" + package["version"]
            directory = Path(package["manifest_path"]).parent
            notices = [
                p
                for p in (sorted(directory.glob("LICENSE*")) + sorted(directory.glob("COPYING*")))
                if p.is_file()
            ]
            if not notices:
                raise RuntimeError(package["name"])
            for notice in notices:
                write_bytes(archive, f"licenses/{folder}/{notice.name}", notice.read_bytes())

    digest = hashlib.sha256(out.read_bytes()).hexdigest()
    print(f"{digest}  {out.as_posix()}")


if __name__ == "__main__":
    main()
