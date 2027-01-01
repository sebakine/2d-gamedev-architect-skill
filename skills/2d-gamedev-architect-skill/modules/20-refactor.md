# /refactor

Role perspective: `gameplay-engineer` (open `agents/gameplay-engineer.md` only for a specific gap).

Characterize current behavior with input traces (use `gda doctor ROOT --rescue --json` on tangled repos to pick the lowest fan-in extraction first). Extract one responsibility behind a narrow port. Inject the old implementation first, then move the logic. Compare event order and performance across restart. Summarize in chat (save `docs/REFACTOR.md` only if requested).

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
