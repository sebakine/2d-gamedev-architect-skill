"""Query OSV for public crates.io (Cargo.lock) and PyPI (requirements-ci.txt) dependencies (Python 3.11+)."""
import json
import re
import tomllib
from pathlib import Path
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]


def locked_python_packages() -> list[tuple[str, str]]:
    req_path = ROOT / "requirements-ci.txt"
    if not req_path.is_file():
        return []
    found = []
    for raw in req_path.read_text(encoding="utf8").splitlines():
        line = raw.strip()
        if not line or line.startswith(("#", "--")):
            continue
        match = re.match(r"^([A-Za-z0-9_.-]+)==([A-Za-z0-9_.-]+)", line)
        if match:
            found.append((match.group(1), match.group(2)))
    return found


def check():
    packages = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf8"))["package"]
    external = [item for item in packages if item.get("source")]
    if not external or any(item["source"] != "registry+https://github.com/rust-lang/crates.io-index"
                           for item in external):
        raise ValueError("Review sources before sending any package metadata")
    subjects = [("crates.io", p["name"], p["version"]) for p in external]
    subjects.extend(("PyPI", name, ver) for name, ver in locked_python_packages())
    queries = [{"package": {"name": name, "ecosystem": eco}, "version": ver}
               for eco, name, ver in subjects]
    request = Request("https://api.osv.dev/v1/querybatch", json.dumps({"queries": queries}).encode(),
                      {"Content-Type": "application/json"})
    with urlopen(request, timeout=30) as response:
        raw = response.read(4_000_001)
        if len(raw) > 4_000_000:
            raise ValueError("OSV response exceeded 4 MB safety cap")
        results = json.loads(raw)["results"]
    alerts = 0
    for (eco, name, ver), result in zip(subjects, results, strict=True):
        if "error" in result or result.get("next_page_token"):
            raise ValueError("Incomplete advisory response")
        for advisory in result.get("vulns", []):
            alerts += 1
            print(eco, name, ver, advisory["id"])
    print(f"OSV checked {len(queries)} locked dependencies ({len(external)} crates, {len(subjects) - len(external)} PyPI), {alerts} matching advisories")
    return int(alerts > 0)


if __name__ == "__main__":
    raise SystemExit(check())
