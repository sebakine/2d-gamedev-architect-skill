# /debug

Role: gameplay-engineer. Use agents/gameplay-engineer.md for the review criteria.

1. **Consult Memory & Dependencies First**: Read the project lessons log under `docs/` and trace only affected module dependencies before scanning the repo so known engine quirks are recognized immediately.
2. **Reproduce Minimally**: Capture build revision, platform, seed, exact input ticks, expected state and observed state before touching code. Strip unrelated visuals or rooms to produce the smallest reproducible scene or headless test.
3. **Strict Root-Cause Sequence**:
   - Write a failing deterministic regression test that reproduces the defect on demand.
   - Trace the first divergent simulation tick or event owner (never mask symptoms with extra flags or delays).
   - Apply the minimal patch at the owning component and re-verify neighboring transitions, visual captures (for visual/layout bugs) and two consecutive level resets.
4. **Persist the Lesson**: Report root cause, fix diff and regression evidence in chat (writing docs/BUG.md when requested) and, when tracking lessons is agreed, append one concise prevention row to the project lessons log under `docs/` using columns `ID | Area | Symptom | Root Cause | Verified Fix | Prevention Rule` so the defect cannot recur.

Report evidence and remaining risk. Keep unresolved work in `Blocker` and set `Next` to a testable action.
