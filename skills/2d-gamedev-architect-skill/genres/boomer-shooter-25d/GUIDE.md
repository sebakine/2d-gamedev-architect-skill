# boomer-shooter-25d

## First play

- Choice — Dodge a visible shot or race a closing door?
- Default — Start with one slow shot so movement teaches the dodge.
- Watch for — A damage cue hidden behind the weapon.
- Check — Strafe past the shot unharmed. The exit stays shut until the last seal.

## Implementation reference

Slice: Strafe and dash through a torchlit 2.5D corridor arena, eliminate telegraphed billboard enemies, collect three key seals and extract through a gated exit portal. Keep 2D XZ collision, projectiles, enemy AI and gate rules strictly separate from 3D corridor meshes, HUD and audio.

- **Movement & collision invariants:** Resolve circle-vs-tile-grid sliding independently on X and Z axes so players never clip corners; normalize diagonal strafe vectors; gate dash bursts with explicit duration, cooldown and brief invulnerability frames (`i-frames`). Support both mouse-look (with clean `Esc` cursor release) and keyboard turn (`Q/E` or arrows).
- **2.5D corridor & billboard readability:** Emit upright exposed wall quads so masonry and rune bands never rotate 90° on X-facing walls. Align 2D enemies and pickups as yaw-locked billboards with zero-halo alpha cutouts (`gda assets --strict`) and dedicated emissive masks for eyes/runes instead of flat uniform tint washout. Keep the centered first-person weapon viewmodel bobbing and recoiling clear of HUD panels and control legends.
- **Combat feel & audio:** Telegraph enemy attacks clearly (`400–600 ms` visual/glow wind-up) before launching high-contrast projectiles; pair hits with `25–50 ms` hitstop, knockback, dynamic muzzle-flash lighting and layered 48 kHz WAV cues audited via `gda audio --strict`.
- **Failure modes to catch:** Triggering the extraction portal with `0/3`, `1/3` or `2/3` seals must leave state `Playing` with visible/audible rejection; repeated hits inside `i-frames` must not stack damage; two consecutive resets (`R`) must clear projectiles and restore full HP, seals and live enemies.
- **Engine verification:** Test 2D grid collision, negative gate rejection, combat damage, dash cooldown and double resets headless (`cargo test --locked` with Bevy `MinimalPlugins`, Godot 4 `RefCounted` or Unity EditMode) before verifying real GPU screenshots (see `showcase/bevy-solaris-breach`).
