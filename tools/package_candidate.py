"""Assemble and verify a private/local distribution candidate under dist/candidate."""
import argparse
import hashlib
import json
import platform
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CANDIDATE = ROOT / "dist/candidate"
TARGETS = (
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
)



def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def rustc_host() -> str:
    output = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True, timeout=15)
    for line in output.splitlines():
        if line.startswith("host:"):
            return line.split()[1]
    raise RuntimeError("Could not determine rustc host triple")


def current_version() -> str:
    return re.search(
        r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf8"), re.M
    )[1]


def verify_checksums(candidate_dir: Path) -> list[dict]:
    sums_path = candidate_dir / "SHA256SUMS.txt"
    rows = []
    for raw in sums_path.read_text(encoding="utf8").splitlines():
        if not raw.strip():
            continue
        expected, name = raw.split("  ", 1)
        if not re.fullmatch(r"[0-9a-f]{64}", expected) or not re.fullmatch(r"gda-[a-z0-9_-]+\.zip", name):
            raise ValueError("Invalid checksum entry")
        if any(row["name"] == name for row in rows):
            raise ValueError("Repeated checksum entry")
        target = candidate_dir / name
        if target.is_symlink():
            raise ValueError("Unexpected archive link")
        if not target.is_file():
            raise ValueError(f"Checksum target missing: {name}")
        actual = sha256_file(target)
        if actual != expected:
            raise ValueError(f"Checksum mismatch for {name}: {actual} != {expected}")
        rows.append({"name": name, "sha256": actual, "bytes": target.stat().st_size})
    if not rows:
        raise ValueError("Empty SHA256SUMS.txt")
    if {p.name for p in candidate_dir.glob("*.zip")} != {row["name"] for row in rows}:
        raise ValueError("Unexpected ZIP inventory")
    return rows


def assemble(target_triple: str | None = None) -> dict:
    host = target_triple or rustc_host()
    if host not in TARGETS:
        raise ValueError(f"Unsupported target triple: {host!r}")
    version = current_version()
    cli_archive = ROOT / f"dist/gda-{host}.zip"
    if not cli_archive.is_file():
        raise FileNotFoundError(f"Missing CLI archive: {cli_archive}")

    plugin_names = [
        "gda-plugin-antigravity.zip",
        "gda-plugin-claude.zip",
        "gda-plugin-codex.zip",
        "gda-plugin-cursor.zip",
        "gda-skills-standalone.zip",
    ]
    sources = [(cli_archive, cli_archive.name, "cli-archive")]
    for name in plugin_names:
        src = ROOT / "dist/plugins" / name
        if not src.is_file():
            raise FileNotFoundError(f"Missing plugin archive: {src}")
        kind = "standalone-skills" if name == "gda-skills-standalone.zip" else "host-plugin"
        sources.append((src, name, kind))

    if CANDIDATE.exists():
        shutil.rmtree(CANDIDATE)
    CANDIDATE.mkdir(parents=True)

    artifact_records = []
    checksum_lines = []
    for src, name, kind in sorted(sources, key=lambda item: item[1]):
        dst = CANDIDATE / name
        shutil.copy2(src, dst)
        digest = sha256_file(dst)
        checksum_lines.append(f"{digest}  {name}")
        artifact_records.append(
            {
                "name": name,
                "kind": kind,
                "bytes": dst.stat().st_size,
                "sha256": digest,
            }
        )

    (CANDIDATE / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n", encoding="utf8", newline="\n")
    verify_checksums(CANDIDATE)

    # Render a local Scoop candidate manifest using the real Windows archive SHA-256
    # without publishing or committing placeholder hashes.
    local_manifests = []
    if host == "x86_64-pc-windows-msvc":
        win_entry = next(a for a in artifact_records if a["name"] == f"gda-{host}.zip")
        tmpl = (ROOT / "packaging/scoop/gda.json.tmpl").read_text(encoding="utf8")
        rendered = (
            tmpl.replace("{{VERSION}}", version)
            .replace("{{TAG}}", f"v{version}")
            .replace("{{ASSET}}", win_entry["name"])
            .replace("{{SHA256}}", win_entry["sha256"])
        )
        if "{{" in rendered or "REPLACE_WITH" in rendered:
            raise ValueError("Unresolved placeholder in local Scoop candidate")
        parsed = json.loads(rendered)
        if parsed["architecture"]["64bit"]["hash"] != win_entry["sha256"]:
            raise ValueError("Scoop manifest hash mismatch")
        out_scoop = CANDIDATE / "scoop-gda.local.json"
        out_scoop.write_text(json.dumps(parsed, indent=2) + "\n", encoding="utf8", newline="\n")
        local_manifests.append(out_scoop.name)

    manifest = {
        "status": "private_local_candidate",
        "published": False,
        "current_cli_version": version,
        "candidate_version": version,
        "version_source": "Cargo.toml",
        "frozen_claude_directory_version": "1.3.5",
        "built_on": {
            "system": platform.system(),
            "arch": platform.machine(),
            "rustc_host": host,
        },
        "artifacts": artifact_records,
        "local_preview_manifests": local_manifests,
        "verification_scope": {
            "packaged_locally": [
                f"cli:{host}",
                "plugins:claude,codex,cursor,antigravity",
                "standalone_skills:claude,codex,antigravity,cursor,windsurf,gemini,generic",
            ],
            "pending_hosted_or_external": [
                *("cli:" + target for target in TARGETS if target != host),
                "hosted:final_checksums_and_attestations",
                "hosts:interactive_activation",
                "channel:scoop_live_install",
                "channel:homebrew_live_install",
                "channel:claude_directory_update",
                "channel:github_release_publication",
            ],
        },
    }
    (CANDIDATE / "candidate-manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf8", newline="\n"
    )
    print(
        f"Private candidate assembled in dist/candidate ({len(artifact_records)} archives, "
        f"host={host}, SHA256SUMS.txt verified)"
    )
    return manifest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Override target triple (e.g. aarch64-apple-darwin for cross builds)")
    assemble(parser.parse_args().target)
