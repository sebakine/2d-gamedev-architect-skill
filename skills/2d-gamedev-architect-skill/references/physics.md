# Physics & Deterministic Simulation

Keep gameplay simulation deterministic, unit-consistent, and decoupled from display refresh rates.

## Fixed Timestep & Input Hygiene
- **Fixed tick:** Run movement, timers, AI, and collisions at a fixed rate (`60 Hz` / `64 Hz`). Never scale physics directly by raw variable `dt` or bake presentation rounding into sim coordinates.
- **Spiral-of-death clamp:** Cap accumulated frame delta (`<= 0.1 s` or max 4 ticks/frame) so OS hitches never stall the loop.
- **Edge-buffered input:** Capture `just_pressed` in `Update`, buffer it, and consume once in `FixedUpdate`. Test `0`-tick and `2`-tick frames so edges never drop or double-fire.
- **Interpolation:** Sync transforms in `Update` from sim state without re-applying `dt` to absolute poses.

## Collisions & Platformer Feel
- **Anti-tunneling:** Sweep rays or sub-step whenever `speed * dt >= min_wall_thickness * 0.5`.
- **Axis-separated sliding (top-down / 2.5D):** Resolve X then Z/Y independently; normalize diagonal wish vectors to `1.0×` speed. Unit-test corners and thin seams for snagging/clipping.
- **Jump equations:** From peak height `h` and apex time `t`, derive `g = 2h / t^2` and `v0 = -2h / t`. Apply `1.5–1.8×` descent gravity, `0.45–0.55×` early-release cut, terminal fall cap, and ceiling corner nudges.
- **Coyote & jump buffer:** Track explicit ms timers (`90 ms` coyote, `120 ms` buffer), disarm coyote until fresh ground contact, and unit-test exact boundary ticks (`89/91 ms`, `119/121 ms`).
- **Slopes, platforms & hitstop:** Snap slopes `<= 45°` with zero drift; inherit moving-platform delta once per tick; isolate `25–60 ms` impact hitstop from cooldown/audio invariants.
