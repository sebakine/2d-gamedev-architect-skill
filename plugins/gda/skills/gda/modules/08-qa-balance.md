# /qa — measure, reproduce, tune

Write `docs/QA.md` with build ID, device, browser, seed, inputs, expected/actual, severity and evidence path. Distinguish pass, fail and untested. Reproduce on the exported build. Keep one variable per tuning experiment.

## Balance

Save `data/balance.csv`. For positive damage and interval, damage=max(1,raw−armor), hits=ceil(hp/damage), time to kill=(hits−1)×interval assuming an immediate guaranteed first hit. Net coins per attempt=reward−cost. Attempts to buy from zero=ceil(price/net) for positive net, otherwise unreachable for positive price. Flag impossible purchases and one-shot outliers.

| enemy | hp | raw | armor | interval_s | hits | ttk_s | reward | cost | price | attempts |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| mite | 20 | 8 | 2 | 0.5 | 4 | 1.5 | 10 | 2 | 40 | 5 |
| guard | 48 | 10 | 2 | 0.6 | 6 | 3.0 | 15 | 5 | 40 | 4 |

Compare predicted TTK with median observed over 20 seeded fights. Model misses and travel separately. Check economy after losses, repeated rewards and retries.

## Web smoke test

Verify HTML5, WebGL and browser UI builds using a QA-only web bridge. Supply the local preview address, start action, canvas selector, performance budgets and evidence destination. If browser automation is unavailable, record the test specification in `tests/slice.spec.ts` and mark it pending.

Required QA bridge contract on the game canvas:
- Set `data-ready="true"` only after the first playable frame renders.
- Initialize `data-frames="0"` and `data-jumps="0"` while grounded.
- Increment `data-frames` once per actual rendered frame and `data-jumps` only on accepted jumps.

Required smoke test assertions:
1. Capture all uncaught page errors and console errors; require zero errors.
2. Wait for the visible canvas and `data-ready="true"`; confirm load time stays under 5000 ms.
3. Focus the canvas, confirm `data-jumps="0"`, trigger the jump input (`Space`), and confirm `data-jumps="1"`.
4. Sample `data-frames` across a 2000 ms steady-state window and require at least 50 FPS.
5. Save a canvas frame capture and JSON metrics summary (`loadMs`, `fps`, `errors`) as evidence, and inspect the frame for blank output.

The load sample includes automation delay. Set thresholds before testing on comparable hardware. Repeat five cold starts and report worst load and lowest sample. For mobile also test touch, background/resume and thermal throttling on physical devices.

## Domain regression

Verify the `/arch` Locomotion contract with unit tests in the game's engine:
- **Godot 4** (GDScript unit test `test_locomotion` under `test/unit/`): assert that `resolve(false, -1.0)` returns `RISING`, `resolve(false, 0.0)` returns `FALLING`, and `resolve(true, 0.0)` returns `GROUNDED`.
- **Unity EditMode** (`LocomotionTests`): assert that calling `Resolve(false, 0f)` followed by `Resolve(false, 1f)` stays in `Falling` and emits `Changed` exactly once.

## Studio Visual & Presentation Gate (Tests ≠ Done)

Passing unit tests and static audits is **necessary, never sufficient**. Before signing off any playable vertical slice or release candidate:
1. Verify clean module boundaries, zero cycles, zero god objects, and engine anti-pattern hygiene across the project.
2. Capture **real rendered screenshots** from the live engine across opening, combat/core interaction, traversal and win/loss states.
3. Inspect each capture with `technical-artist` + `shader-vfx-artist` + `level-designer` criteria: confirm zero coder-art placeholders (`ColorRect`/unlit boxes unless explicitly locked as graybox), clean alpha/chroma edges, readable silhouettes and lighting contrast, non-clipped HUD, and reachable platform/wall geometry.
4. Verify `sound-designer` audio buses, seamless ambience loop, SFX variation and mute readability (`M`), plus reduced-motion mode (`V`) if applicable.
5. When tracking lessons is agreed, append every defect found and its verified prevention rule to the project lessons log under `docs/` (LESSONS Markdown file).

Block release on crashes, lost progress, broken slice paths or unaddressed visual/presentation defects. Record failing task in Blocker or route verified builds to /security.
