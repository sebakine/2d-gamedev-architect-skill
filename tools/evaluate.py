"""Repeatable offline CLI checks. Prime the tokenizer cache before offline use."""
import json
import math
import os
import platform
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

if __package__:
    from . import context_cost
else:
    import context_cost

BASE = Path(__file__).resolve().parents[1]
SKILL = BASE / "skills/2d-gamedev-architect-skill"
CLI = BASE / "target/release" / ("gda.exe" if os.name == "nt" else "gda")
ROUTES = json.loads((SKILL / "routes.json").read_text(encoding="utf8"))
TEMPLATE = (SKILL / "templates/STATE_TEMPLATE.md").read_text(encoding="utf8")


def invoke(root, *args, expected=0):
    result = subprocess.run([CLI, *args], cwd=root, capture_output=True, timeout=30)
    if result.returncode != expected:
        raise RuntimeError((args, result.returncode, result.stderr.decode(errors="replace")))
    return json.loads(result.stdout) if expected == 0 else None


def routing(root):
    state = root / "docs/STATE.md"
    state.parent.mkdir()
    results = {}

    def case(label, expected, request=None):
        args = ["next", "."]
        if request:
            args.append(request)
        before = state.read_bytes() if state.exists() else None
        actual = invoke(root, *args)
        after = state.read_bytes() if state.exists() else None
        results[label] = (actual["route"] == expected and
                          actual["module"] == ROUTES[expected] and before == after)

    case("empty", "/pitch")
    markers = {"project.godot": "", "ProjectSettings/ProjectVersion.txt": "m_EditorVersion: 6000",
               "package.json": '{"dependencies":{"phaser":"3"}}'}
    for name, contents in markers.items():
        path = root / name
        path.parent.mkdir(exist_ok=True)
        path.write_text(contents)
        case(name, "/doctor")
        path.unlink()
    state.write_text(TEMPLATE.replace("Phase=/pitch", "Phase=/qa"))
    case("resume", "/qa", "/resume")
    case("override", "/review", "/review")
    for route in ("/prototype", "/refactor", "/lite", "/ui", "/save", "/level", "/juice"):
        case("gate " + route, "/pitch", route)
    loop = TEMPLATE.replace("Loop=undecided", "Loop=escape")
    state.write_text(loop)
    case("missing scope", "/plan", "/prototype")
    scope = loop.replace("Slice=unplanned", "Slice=room")
    state.write_text(scope)
    case("missing contracts", "/arch", "/prototype")
    state.write_text(scope.replace("Contracts=pending", "Contracts=confirmed"))
    for route in ROUTES:
        if route != "/resume":
            case("explicit " + route, route, route)
    state.write_text(TEMPLATE.replace("Engine=undecided", "Engine=unity"))
    (root / "project.godot").touch()
    case("engine conflict", "/doctor", "/prototype")
    return results


def context():
    import tiktoken
    codec = tiktoken.get_encoding("o200k_base")

    def count(name):
        return len(codec.encode((SKILL / name).read_text(encoding="utf8")))

    common = sum(map(count, ("SKILL.md", "routes.json", "templates/STATE_TEMPLATE.md")))
    modules = {route: count(path) for route, path in ROUTES.items()}
    # Keep the original six scenarios comparable. Measure optional lookups separately.
    shipping = {phase: common + modules[phase] + count("agents/producer.md") +
                count("engines/godot/GUIDE.md") + count("genres/metroidvania/GUIDE.md")
                for phase in ("/export", "/release")}
    shipping["/release"] += count("templates/RELEASE_TEMPLATE.md")
    shipping["optional_version_matrix"] = count("docs/VERSION-SUPPORT.md")
    return {"shipping": shipping, "scenarios": context_cost.measure(ROUTES, count, common), "common": common, "modules": modules,
            "median_one": common + statistics.median(modules.values()),
            "max_one": common + max(modules.values()), "all": common + sum(modules.values())}


def benchmark(root):
    root.mkdir()
    for i in range(200):
        (root / f"unit{i}.ts").write_text(f"import './unit{(i+1)%200}';\n" + "let value = 0;\n" * 99)
    args = ["analyze", ".", "--json"]
    baseline = invoke(root, *args)
    if baseline["script_edges"] != 200 or baseline["scripts"] != 200:
        raise ValueError(f"Unexpected synthetic benchmark counts: {baseline}")
    if invoke(root, *args, "--index") != baseline:
        raise ValueError("Initial indexed run differed from full baseline")
    samples = {"full": [], "indexed": []}
    for i in range(20):
        for mode in (list(samples) if i % 2 == 0 else list(reversed(samples))):
            extra = ["--index"] if mode == "indexed" else []
            start = time.perf_counter_ns()
            output = invoke(root, *args, *extra)
            samples[mode].append(round((time.perf_counter_ns() - start) / 1e6, 3))
            if output.pop("reused_scripts") != (200 if extra else 0):
                raise ValueError("Unexpected reused_scripts count")
            if output != {k: v for k, v in baseline.items() if k != "reused_scripts"}:
                raise ValueError("Benchmark output drifted from baseline")
    return {k: {"median_ms": statistics.median(v), "p95_ms": sorted(v)[math.ceil(len(v)*.95)-1],
                "samples_ms": v} for k, v in samples.items()}


def safety(root):
    results = {}
    invoke(root, "next", ".", "/unknown", expected=2)
    results["unknown_route_rejected"] = True
    invoke(root, "report", expected=2)
    results["empty_report_rejected"] = True
    marker = root / ".cursor/skills/2d-gamedev-architect-skill/SKILL.md"
    marker.parent.mkdir(parents=True)
    marker.write_text("private changes")
    for action in ("install", "update", "uninstall"):
        invoke(root, action, "--host", "cursor", expected=2)
        results[action + "_preserves_foreign_folder"] = marker.read_text() == "private changes"
    return results


if __name__ == "__main__":
    import tiktoken
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        report = {"version": subprocess.check_output([CLI, "--version"], timeout=15).decode().strip(),
                  "system": platform.system(), "arch": platform.machine(),
                  "tokenizer": tiktoken.__version__, "context": context(),
                  "routing": routing(root), "safety": safety(root),
                  "performance": benchmark(root / "bench")}
    dest = BASE / "dist/evaluation.json"
    dest.parent.mkdir(exist_ok=True)
    dest.write_text(json.dumps(report, indent=2) + "\n", encoding="utf8")
    for key in ("routing", "safety"):
        checks = report[key]
        print(key, sum(checks.values()), "/", len(checks))
        if not all(checks.values()):
            raise SystemExit([case for case, ok in checks.items() if not ok])
    context_data = report["context"]
    if context_data["common"] > 1437 * 1.05 or context_data["scenarios"]["median"] > 2965 * 1.10:
        raise SystemExit("Context budget exceeded against 96bbd5b. Review dist/evaluation.json")
    print(dest.name)
