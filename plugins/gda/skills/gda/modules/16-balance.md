# /balance

Role: systems-designer. Use the systems-designer profile under agents/ for the review criteria.

Keep all combat, progression and economy parameters in external CSV or JSON balance files under `data/`, never hardcoded constants. Log at least twenty seeded runs in data/runs.csv recording seed, damage, TTK, rewards, costs and outcome.

Check boundary states explicitly: zero currency, maximum stacks, rapid repeated pickups and sell/buy loops. Change one parameter at a time, replay identical seeds and retain the before/after comparison table against GDD targets in docs/BALANCE.md.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
