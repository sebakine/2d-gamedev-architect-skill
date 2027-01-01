# /art — visual direction, anti-coder-art pipeline & audio craft

Roles: `technical-artist` + `shader-vfx-artist` + `sound-designer`. Present direction in chat or write docs/ART_AUDIO.md locking the chosen visual track, asset pipeline, lighting/shader bar, texture/audio budgets and import presets before producing final assets.

## Anti-Coder-Art Standard
Placeholder rectangles (`ColorRect`), script-drawn ASCII pixel grids and single-oscillator sine beeps are allowed **only inside `/prototype` graybox**. Never present graybox geometry or flat unlit shapes as a finished vertical slice when the host has image generation, sprite-processing tools, shaders or licensed asset packs available.

## Choose and lock one Visual Track

### Track A — Artisan Pixel-Art (integer grid)
| Tile px | Logical viewport | Tiles | Pixels per world unit |
|---:|---|---|---:|
| 16 | 320×180 | 20×11.25 | 16 |
| 32 | 640×360 | 20×11.25 | 32 |
| 64 | 1280×720 | 20×11.25 | 64 |

- Set `Nearest` texture filtering, no mipmaps, integer viewport scaling `floor(min(avail_w/base_w, avail_h/base_h))`, disciplined color ramp, consistent silhouette contrast and clean pivot/foot baseline alignment. Snap presentation only; never bake pixel rounding into simulation physics.

### Track B — Hand-Painted / Lit 2D & 2.5D (default for modern atmospheric slices)
- Logical viewport `1280×720` (`canvas_items` / `expand` or responsive safe-area layout) with multi-layer depth (`Parallax2D` unshaded painted far backdrop + dynamically lit midground & foreground).
- **Asset Pipeline**: Source cohesive high-craft sprite plates (image generation, painted sheets or licensed studio packs), cut transparent alpha cleanly with chroma-spill suppression, normalize multi-pose sheets onto a shared scale & foot baseline, and generate **tangent-space Normal Maps** (`CanvasTexture` in Godot / Secondary Normal Texture in Unity / normal pass in shaders).
- **Lighting, Shadows & Post-Processing**: Establish moody ambient tint (`CanvasModulate` / ambient color) so warm dynamic lights (`PointLight2D` with PCF shadows + `LightOccluder2D`) contrast against cool key accents (crystals, portals, energy blades). Add subtle HDR Bloom/ACES tonemapping, atmospheric particles and purposeful GLSL/HLSL shaders (hit-flash + rim glow preserving pre-multiplied shader alpha; additive `unshaded` volumetric god-rays and weapon slash arcs).

## Layered Audio Standard (`sound-designer`)
- Keep 48 kHz WAV masters (compressed Ogg/Opus/ADPCM for final web/mobile exports); synthesize or layer **rich multi-component audio** (filtered noise + sub-bass impact + harmonic ring/chime), never raw unadorned sine beeps.
- Route into dedicated `Master` (Compressor/Limiter), `SFX` (room Reverb + `0.92–1.08` pitch jitter + `60 ms` debounce + voice cap), `Ambience`/`Music` (verified click-free loop points + `400 ms` danger crossfade), and `UI` buses.
- Unlock browser audio on first user gesture and verify full readability when played muted (`M` toggle + shape/color HUD redundancy).

## Mandatory Visual Inspection Gate
After importing assets and wiring lighting/shaders, **capture real rendered screenshots directly from the engine** and inspect every frame before sign-off:
- Zero chroma/alpha halos, clipped limbs, stretched sprites or unreadable silhouettes.
- Clear figure-ground separation and warm-vs-cool focal hierarchy.
- Visible collision geometry matches platforms, walls and jump clearances.
- Record creator/license attribution and estimated base RGBA8 budget in chat or docs/ART_AUDIO.md; when tracking lessons is agreed, log discovered visual/import defects in the project lessons log under `docs/`.
