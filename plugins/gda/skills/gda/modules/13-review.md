# /review

Lead role: `qa-engineer`, coordinating a **Cross-Discipline Studio Review** across `gameplay-engineer`, `level-designer`, `technical-artist` / `shader-vfx-artist` and `sound-designer` when auditing a playable milestone. Check the project lessons log under `docs/` and module dependencies before inspecting code so recurring failure modes are tested explicitly.

## Rules of Independent Evidence
- Passing automated tests never certifies playability or visual craft on its own.
- Give fresh reviewers only requirements, changed artifacts, target constraints and **real rendered screenshots/recordings** — exclude author rationale. When isolated reviewer sessions are unavailable, run structured sequential passes per discipline and label the output `self-review`.
- Present severity, location, reproduction, visual/runtime evidence, proposed test and uncertainty in chat (writing docs/REVIEW.md when requested). Require owner decisions on disputed findings.

## Cross-Discipline Studio Checklist
1. **Gameplay & Level**: Fun core loop, fair telegraphs, reachable jumps/walls, negative prerequisite gate, clean double restart.
2. **Visuals & Shaders**: Real rendered frames inspected — zero coder-art leakage, clean alpha cutouts, cohesive lighting/normal-map contrast, readable HUD.
3. **Audio & Accessibility**: Layered SFX/ambience on buses, pitch variation, mute readability and reduced-motion compliance.
4. **Architecture & Drift**: Compare design specs against scenes, handlers and explicit `GDA-Requires:` paths directly within the game root (path presence alone does not verify runtime behavior).

Preserve original files during review. When tracking lessons is agreed, append verified fixes and prevention rules to the project lessons log under `docs/` without erasing initial findings. Report evidence and remaining risk; keep unresolved work in `Blocker` and set `Next` to a testable action.
