# /balance

Role perspective: `systems-designer` (open `agents/systems-designer.md` only for a specific gap).

Keep all combat, progression and economy parameters in data files (`data/balance.csv` or JSON), never hardcoded constants. Log at least twenty seeded runs in `data/runs.csv` recording seed, damage, TTK, rewards, costs and outcome.

Check boundary states explicitly: zero currency, maximum stacks, rapid repeated pickups and sell/buy loops. Change one parameter at a time, replay identical seeds and report the before/after comparison table against GDD targets in chat (save `docs/BALANCE.md` when requested).

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
