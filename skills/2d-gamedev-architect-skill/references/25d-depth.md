# 2.5D & HD-2D Depth

Treat 2.5D as deterministic 2D simulation rendered with disciplined depth, lighting, and sprite clarity. Keep collision geometry strictly 2D (XY side-view/isometric, XZ first-person corridors) so gameplay stays headless-testable.

## Paradigms
- **HD-2D / Lit Parallax:** `unshaded` far horizon for contrast + lit midground/foreground tiles (Normal Maps + warm/cool point lights) + projected ground shadows under airborne actors.
- **First-Person Corridors (DOOM / *Boltgun*):** 3D textured walls/floors/ceilings with `DistanceFog`, dynamic `PointLight`s, and HDR Bloom, paired with yaw-locked 2D billboard sprites and a centered weapon viewmodel.

## Anti-Artifact Rules
- **Upright wall UVs:** Never trust generic cube UVs if X-facing walls rotate 90°; emit explicit upright exposed wall quads (culling hidden faces) so masonry and runes stay horizontal on all sides.
- **Selective emissive masks:** Never tint a whole sprite with flat `emissive` (washes out armor shading); use an `emissive_texture` mask so Bloom hits only eyes, runes, coils, and portal cores.
- **Zero-halo cutouts:** Suppress background spill, bleed neighbor RGB into semi-transparent edges, and verify via `gda assets --strict`.
- **Layering & HUD clearance:** Enforce strict Y-sort/Z bands (`backdrop → decals → shadows → actors → foreground → HUD`), ground airborne actors with shadows, and keep viewmodels clear of HUD panels at `1280×720`/`1280×800`.
- **Light budget:** Cap shadow-casting lights and full-screen transparent fog layers to hold `16.67 ms` at 60 FPS on the weakest target.
