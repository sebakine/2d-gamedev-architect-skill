"""Check an exported local session trace without retaining the conversation."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def evaluate(trace):
    routes = json.loads((ROOT / "skills/2d-gamedev-architect-skill/routes.json").read_text())
    phase = trace["expected_phase"]
    expected = routes[phase]
    # An explicit null represents a chat-only response. Missing fields still fail.
    chat_only = trace["expected_file"] is None
    checks = {"one_phase": set(trace["module_reads"]) == {expected},
              "question_limit": type(trace["questions"]) is int and 0 <= trace["questions"] <= 3,
              "artifact": (not trace["writes"] if chat_only else trace["expected_file"] in trace["writes"]),
              "allowed_writes": set(trace["writes"]) <= set(trace["allowed_writes"])}
    before, after = trace["before"], trace["after"]
    if chat_only:
        checks["unchanged_state"] = before == after
        if before == {} or after == {}:
            checks["preserved_locks"] = before == after
            checks["state_budget"] = before == after
            checks["handoff"] = trace["expected_handoff"] is None
            return checks
    locked = {v.strip() for v in before["Locked"].split(",")} - {"none"}
    checks["preserved_locks"] = all(key in before and before[key] == after.get(key)
                                    and key in {v.strip() for v in after["Locked"].split(",")}
                                    for key in locked)
    checks["state_budget"] = 0 < len(after) <= 30 and all(
        isinstance(v, str) and len(v.splitlines()) == 1 and not v.endswith(("\n", "\r"))
        for v in after.values())
    checks["handoff"] = after.get("Phase") == trace["expected_handoff"] in routes
    return checks


if __name__ == "__main__":
    checks = evaluate(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig")))
    print(json.dumps(checks, indent=2))
    sys.exit(0 if all(checks.values()) else 1)
