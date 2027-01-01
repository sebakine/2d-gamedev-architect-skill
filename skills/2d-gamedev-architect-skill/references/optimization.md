# Performance & Frame-Pacing Optimization

Measure on the weakest target first, change one variable at a time, and define a rollback threshold before optimizing.

## Budgets & Tail Percentiles
- **Hard frame budgets:** `16.67 ms` at `60 FPS` (`8.33 ms` at `120 FPS`, `33.33 ms` at `30 FPS`).
- **Steady-state capture:** Warm up shaders, capture `>= 100` frames during worst-case combat, and check `p50`/`p95`/`p99` plus over-budget frames via `gda frames trace.csv 60 --json`.
- **Hunt tail spikes first:** A `12 ms` median with `28 ms` `p99` stutters; fix `p95`/`p99` spikes before micro-optimizing average CPU.

## CPU vs GPU Isolation
1. **Halve render resolution** or disable Bloom/shadows/fog: sharp drop = **GPU fill-rate / overdraw bound**.
2. **Disable heavy update/AI systems:** sharp drop = **CPU simulation / GC / lookup bound**.
3. **First-use freezes:** Eliminate synchronous loads (`load()`, `Resources.Load`, uncached `AssetServer::load`) and warm up shader pipelines.

## High-Leverage Audits
- **Hot-loop slop (`gda slop --strict`):** Ban per-frame logs (`print`, `Debug.Log`, `console.log`, `println!`), scene lookups (`GameObject.Find`, `GetComponent`, `Camera.main`), hot loads, and listener registrations.
- **Draw calls & steady-state memory:** Pack sprites into atlases, reuse materials, avoid 4+ full-screen transparent quads, pool bullets/particles, and only rebuild HUD text when values change.
- **VRAM & Audio (`gda assets --strict`, `gda audio --strict`):** A `4096×4096` RGBA8 PNG uses `64 MiB` base (`~85.3 MiB` with mipmaps); enforce `.gdarc.json` budgets. Keep short SFX as 48 kHz WAV masters, but compress long music/ambience (`>= 10 s` / `>= 2 MiB`) to Ogg/Opus.
- Compare identical paired scenes before keeping any optimization.
