# /bootstrap — document an existing game

Start with a read-only inventory. Inspect project markers, tracked design files, entry scene, controls and one representative test. Use gda doctor and gda analyze when available. If multiple games share a workspace, identify the active root before writing. Never infer a framework from the folder name.

Trace one loop from input to outcome. Distinguish observed facts, assumptions and missing decisions. Reconcile engine, target and rules with locked state. Stop for explicit decisions on conflicts.

Create missing project docs only when requested or after confirming bootstrap scope. In `docs/GDD.md` record the observed goal, failure, retry and evidence. In `docs/ARCHITECTURE.md` identify ownership and event paths. Add a testable next task to a new `docs/ROADMAP.md`. For existing documents propose a small diff instead of replacing them. Keep code, imports and build configuration unchanged.

For inspection alone, return findings in chat and stop. Persist confirmed values in docs/STATE.md only with explicit tracking approval (30 lines maximum). Leave unknowns undecided. Route to /pitch for an unclear loop, /plan for missing scope, or /review for existing contracts.
