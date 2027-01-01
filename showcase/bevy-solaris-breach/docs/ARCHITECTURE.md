# SOLARIS BREACH — Architecture

## Boundaries (Clean 2.5D Separation)
- `src/domain/` — **Pure Rust simulation (zero rendering/audio/window deps):**
  - `map.rs`: 15×15 tile citadel layout, solid-wall circle-vs-grid collision sliding, line-of-sight raycast, spawn points, seal & gate coordinates.
  - `sim.rs`: Deterministic `SimWorld` state (`Playing`, `Won`, `Lost`), player kinematics + dash cooldown + invulnerability frames, hitscan/projectile pulse bolts, demon sentinel AI states (`Patrol`, `Telegraph`, `Attack`, `Dead`), 3-seal counter, negative-gated Extraction Gate, structured `SimEvent` queue, and idempotent `reset()`.
- `src/app/` — **Headless Bevy ECS Bridge (`MinimalPlugins`-safe):**
  - `mod.rs`: `SolarisCorePlugin` wrapping `SimWorld` as a Bevy `Resource`, `InputBuffer` (edge-buffered actions consumed once in `FixedUpdate` at 64 Hz), `SimEvents` buffered `Message`s (Bevy 0.17), and deterministic `MinimalPlugins` integration tests.
- `src/adapters/` — **Bevy 0.17 2.5D Presentation, Input, HUD & Audio:**
  - `world3d.rs`: 3D obsidian corridors, floor/ceiling meshes, emissive rune accents, `PointLight` braziers + muzzle-flash pulse, `DistanceFog`, HDR `Camera3d` + `Bloom`, camera bob/trauma, and billboard quads facing the camera.
  - `hud.rs`: Crisp DOOM-style bottom HUD bar (HP pips, Seal diamonds, Dash meter, reticle, control strip, victory/defeat banner) + animated 2D first-person Solar Pulse Cannon viewmodel with bob, recoil, and flash.
  - `input.rs`: Keyboard/mouse capture (`WASD`, mouse look + `Q/E`/Arrow turn, `LMB`/`Space`/`J` fire, `Shift` dash, `R` reset, `M` mute).
  - `audio.rs`: 48 kHz `.wav` playback consuming `SimEvent` messages with mute state.

## Schedules & Determinism
- `Update`: Sample keyboard/mouse into `InputBuffer`, sync 3D camera/billboard transforms, update HUD/viewmodel, trigger audio & VFX bursts.
- `FixedUpdate` (`64 Hz`): Advance `SimWorld::step(fixed_dt, &actions)` once per tick, consume buffered edge inputs once, emit `SimEvent`s.

## Required Assets
GDA-Requires: assets/textures/wall_obsidian.png
GDA-Requires: assets/textures/floor_basalt.png
GDA-Requires: assets/textures/ceiling_vault.png
GDA-Requires: assets/textures/portal_gate.png
GDA-Requires: assets/sprites/demon_sentinel.png
GDA-Requires: assets/sprites/solar_seal.png
GDA-Requires: assets/sprites/pulse_cannon.png
GDA-Requires: assets/audio/pulse_fire.wav
