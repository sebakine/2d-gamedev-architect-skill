# SOLARIS BREACH — Game Design Document

## Promise
For indie action-FPS fans and Rust game developers, **SOLARIS BREACH** is a crisp 2.5D DOOM-style boomer shooter built in Bevy 0.17 where you strafe, dash, and blast through a torchlit obsidian citadel to claim three Solar Seals and unseal the Extraction Gate.

## Loop
Move / strafe / dash + aim (`WASD` + `Mouse` or `Q/E`/Arrow turn + `Shift` dash) → read demon sentinel telegraph → fire Solar Pulse Cannon (`LMB` / `Space` / `J`) → hitstop + muzzle-flash light pulse + knockback + crystal audio cue → collect 3 Solar Seals → unseal Extraction Gate → win or instant retry (`R`).

## Visual & Audio Direction
- **Art Track:** Retro-modern crisp 2.5D (*Warhammer 40,000: Boltgun* × *Prodeus*): tileable obsidian masonry walls with glowing golden/cyan sigils, dark basalt floor & vaulted ceiling, painted-crisp billboard demon sentinels and Solar Seals (strictly audited with `gda assets --strict` for zero fake transparency and zero alpha halos), plus a 2D first-person Solar Pulse Cannon viewmodel with bobbing, recoil kick, and dynamic muzzle flash.
- **Lighting & Post-FX:** Bevy 3D `PointLight` braziers/seals/muzzle flash, `DistanceFog` atmospheric depth, and HDR `Bloom` (`NATURAL`).
- **Audio:** 48 kHz procedural/layered `.wav` bank (`ambient_citadel`, `pulse_fire`, `demon_hit`, `demon_die`, `player_hit`, `dash_whoosh`, `seal_pickup`, `gate_locked`, `gate_open`, `victory`) with `M` mute toggle and clean headless `MinimalPlugins` separation.

## Slice
- **Arena:** 1 hand-crafted 15×15 corridor citadel (Entrance Sanctum, Twin Brazier Hall, East & West Seal Alcoves, Northern Altar, and the Sealed Extraction Gate).
- **Entities:** 1 Player (5 HP, 120° crisp strafe + dash with i-frames, rapid pulse cannon), 3 Billboard Sentinel Demons (patrol, wind-up telegraph, plasma bolt volley, knockback & death dissolve), 3 Solar Seals, 1 Sealed Extraction Gate.
- **Win:** Collect 3/3 Solar Seals and step into the unsealed Extraction Gate.
- **Loss:** Reach 0 HP (player enters `Lost` state, instant clean reset with `R`).
- **Controls:** `WASD` move/strafe, `Mouse` or `Left/Right`/`Q/E` turn, `LMB`/`Space`/`J` fire, `Shift` dash, `R` reset, `M` audio mute, `Esc` release/capture cursor.

## Targets
- **Engine:** Bevy `0.17` (Rust `1.100.1`, isolated `[workspace]` crate).
- **Platform:** Windows / Linux / macOS Desktop (`1280×720`, 60 FPS / 16.67 ms budget, `FixedUpdate` at 64 Hz).

## Acceptance
1. **Negative Gate Test:** Attempting to trigger the Extraction Gate with 0/3, 1/3, or 2/3 Solar Seals MUST keep state `Playing`, keep gate sealed, emit a `GateRejected` event, and never trigger victory.
2. **Combat & Damage:** Firing a pulse bolt into a Demon Sentinel reduces HP, kills at 0 HP, and applies player damage with invulnerability frames (rejecting duplicate hits during i-frames).
3. **Collision & Dash:** Player cannot clip through solid corridor walls; dash grants brief burst velocity + cooldown gating.
4. **Reset Hygiene:** Two consecutive resets (`R`) restore full HP (5), 0/3 seals, sealed gate, 3 live demons, and 0 lingering projectiles.
5. **GDA Static & Visual Gates:** `cargo test --locked`, `cargo clippy --all-targets -- -D warnings`, `gda validate`, `gda analyze --strict`, `gda slop --strict`, `gda assets --strict` all pass with 0 errors/warnings; real rendered screenshots inspected for readability, lighting, and zero sprite artifacts.

## Cost and cuts
- **Cadence:** Vertical slice showcase.
- **Deferred:** Multi-level campaign, weapon wheel, key rebinding UI, multiplayer, and procedural level generator.
