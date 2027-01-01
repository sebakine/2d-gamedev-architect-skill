# /optimize

Start with the slowest reproducible moment. Consult `agents/performance-engineer.md` only for a specific gap.

Profile the same scene on target hardware after warmup. Record p50/p95 frame time, draw calls, allocations and memory. Isolate CPU or GPU cost using controlled toggles. Change one bottleneck, repeat and revert regressions. Report before/after in chat. Save docs/PERF.md only on request.

State remaining risk and one next check.

Run `gda frames frames.csv 60` with the actual trace path and target FPS. One positive millisecond duration per line, optional frame_ms header. Capture at least 100 steady-state frames. Exit 1 signals a p95 budget miss, 2 invalid input. Without the CLI, sort the durations and use rank ceil(0.95 × count) starting at one. Report p99 and over-budget count even on a pass.
