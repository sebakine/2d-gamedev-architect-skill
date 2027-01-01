# boomer-shooter-25d

## First play

- Choice — Dodge a visible shot or race a closing door?
- Default — Start with one slow shot so movement teaches the dodge.
- Watch for — A damage cue hidden behind the weapon.
- Check — Strafe past the shot unharmed. The exit stays shut until the last seal.

## Implementation reference

Slice: Strafe and dash through a torchlit 2.5D corridor arena, eliminate telegraphed billboard enemies, collect three key seals and extract through a gated exit portal. Keep 2D XZ collision, projectiles, enemy AI and gate rules strictly separate from 3D corridor meshes, HUD and audio.

- **Movement and collision invariants:** Resolve circle-vs-tile-grid sliding independently on X and Z axes so players never clip corners; normalize diagonal strafe vectors; gate dash bursts with explicit duration, cooldown and brief invulnerability frames (`i-frames`). Support both mouse-look (with clean `Esc` cursor release) and keyboard turn (`Q/E` or arrows).
- **2.5D corridor and billboard readability:** Emit upright exposed wall quads so masonry and rune bands never rotate 90° on X-facing walls. Align 2D enemies and pickups as yaw-locked billboards with zero-halo alpha cutouts and dedicated emissive masks for eyes and runes instead of flat uniform tint washout. Keep the centered first-person weapon viewmodel bobbing and recoiling clear of HUD panels and control legends.
- **Combat feel and audio:** Telegraph enemy attacks clearly (`400–600 ms` visual and glow wind-up) before launching high-contrast projectiles; pair hits with `25–50 ms` hitstop, knockback, dynamic muzzle-flash lighting and layered 48 kHz WAV cues checked for clipping and silence.
- **Failure modes to catch:** Triggering the extraction portal with zero, one or two seals must leave state `Playing` with visible and audible rejection; repeated hits inside `i-frames` must not stack damage; two consecutive resets (`R`) must clear projectiles and restore full HP, seals and live enemies.
- **Engine verification:** Test 2D grid collision, negative gate rejection, combat damage, dash cooldown and double resets in headless domain unit tests before verifying real rendered frames on target hardware.
