# /art — visual direction, anti-coder-art pipeline & audio craft

Roles: `technical-artist` + `shader-vfx-artist` + `sound-designer`. Present direction in chat; write `docs/ART_AUDIO.md` when requested or locking the chosen visual track, asset pipeline, lighting/shader bar, texture/audio budgets and import presets before producing final assets.

## Creative Direction

Reuse up to three approved principles from chat or the brief. Connect each to a player action, visual cue, sound and test at play size. For quiet exploration, pair a steady outline with a soft note. Verify it works muted. Offer an alternative for conflicts. For advice only stop before asset production.

## Anti-Coder-Art Standard
Placeholder rectangles (`ColorRect`), script-drawn ASCII pixel grids and single-oscillator sine beeps are allowed **only inside `/prototype` graybox**. Never present graybox geometry or flat unlit shapes as a finished vertical slice when the host has image generation, sprite-processing tools, shaders or licensed asset packs available.

## Choose and lock one Visual Track

### Track A — Artisan Pixel-Art (integer grid)
| Tile px | Logical viewport | Tiles | Pixels per world unit |
|---:|---|---|---:|
| 16 | 320×180 | 20×11.25 | 16 |
| 32 | 640×360 | 20×11.25 | 32 |
| 64 | 1280×720 | 20×11.25 | 64 |

- For pixel-perfect presentation test `Nearest` filtering without mipmaps and integer viewport scaling `floor(min(avail_w/base_w, avail_h/base_h))`, disciplined color ramp, consistent silhouette contrast and clean pivot/foot baseline alignment. If the factor is zero, use a smaller logical viewport or approved downsampling. Snap presentation only; never bake pixel rounding into simulation physics.

### Track B — Hand-Painted / Lit 2D & 2.5D (default for modern atmospheric slices)
- Logical viewport `1280×720` (`canvas_items` / `expand` or responsive safe-area layout) with multi-layer depth (`Parallax2D` unshaded painted far backdrop + dynamically lit midground & foreground).
- **Asset Pipeline**: Source cohesive high-craft sprite plates (image generation, painted sheets or licensed studio packs), cut transparent alpha cleanly with chroma-spill suppression, normalize multi-pose sheets onto a shared scale & foot baseline, and generate **tangent-space Normal Maps** (`CanvasTexture` in Godot / Secondary Normal Texture in Unity / normal pass in shaders).
- **Lighting, Shadows & Post-Processing**: Establish moody ambient tint (`CanvasModulate` / ambient color) so warm dynamic lights (`PointLight2D` with PCF shadows + `LightOccluder2D`) contrast against cool key accents (crystals, portals, energy blades). If the renderer and art direction support it, test subtle HDR Bloom/ACES tonemapping, atmospheric particles and purposeful GLSL/HLSL shaders (hit-flash + rim glow preserving pre-multiplied `COLOR.a`; additive `unshaded` volumetric god-rays and weapon slash arcs).

### Track C — Stylized Vector / Clean Canvas 2D (fast web & bright/cozy slices)
- Use layered silhouettes, disciplined 3-value separation (low-contrast background, mid-value terrain, high-contrast foreground/hazards), soft drop/contact shadows under actors, crisp typography, and subtle motion cues (dust, trail, squash-and-stretch) rather than raw untextured boxes.

## Layered Audio Standard (`sound-designer`)
- Keep 48 kHz WAV masters (compressed Ogg/Opus/ADPCM for final web/mobile exports); synthesize or layer **rich multi-component audio** (filtered noise + sub-bass impact + harmonic ring/chime), never raw unadorned sine beeps.
- Route into dedicated `Master` (Compressor/Limiter), `SFX` (room Reverb + `0.92–1.08` pitch jitter + `60 ms` debounce + voice cap), `Ambience`/`Music` (verified click-free loop points + `400 ms` danger crossfade), and `UI` buses.
- Unlock browser audio on first user gesture and verify full readability when played muted (`M` toggle + shape/color HUD redundancy).

## Translate feedback into a controlled test

Reproduce the symptom at gameplay scale. Compare the same frame with one variable changed. Treat each cause as a hypothesis.

| Player feedback | First comparison | Pass condition |
|---|---|---|
| Looks plastic · parece de plástico | Disable specular, then vary roughness where supported | Material reads correctly as the light moves |
| Looks flat · se ve plano | Isolate ambient and key lights on each depth layer | Foreground separates without losing the player |
| Floor flickers · parpadea el suelo | Pan slowly with fixed zoom, inspect atlas padding, overlaps and camera snapping | No seams across a full tile |
| Everything competes · todo compite | View in grayscale, reduce background contrast | Player, hazards and goal read first |
| Character floats · parece pegado | Compare pivots, contact shadow and light direction | Feet stay grounded throughout the cycle |
| White fringe · borde blanco | Preview on black, white and saturated backdrops | No matte outline at final scale |
| Hits feel weak · golpes sin fuerza | Replay impact muted and with audio | Anticipation, contact and recovery remain legible |

## Sprite import checks

- Compare sheet cell bounds, trimmed offsets, pivot, baseline and collision overlay across poses. Inspect atlas edges at the actual zoom and after compression.
- Check alpha coverage and edge RGB. Match straight or premultiplied source to shader and blend mode. Test padding before changing the source. An opaque background can be intentional.
- For typical color artwork use sRGB decoding in a linear workflow. Import normals and masks as numeric data without sRGB conversion. Match normal orientation and UVs to the sprite. Sweep a light above and below a raised feature, including mirrored frames. Check the green-channel convention before flipping it.

## Mandatory Visual Inspection Gate
After importing assets and wiring lighting/shaders, **capture real rendered screenshots directly from the engine** and inspect every frame before sign-off:
- Zero chroma/alpha halos, clipped limbs, stretched sprites or unreadable silhouettes.
- Clear figure-ground separation and warm-vs-cool focal hierarchy.
- Visible collision geometry matches platforms, walls and jump clearances.
- Record creator/license attribution and estimated base RGBA8 bytes (not measured VRAM) (`gda analyze`) in chat or `docs/ART_AUDIO.md`; when tracking lessons is agreed, log discovered visual/import defects in `docs/LESSONS.md`.

For PNG and WAV evidence, run `gda assets ROOT --heuristics --json` and `gda audio ROOT --strict` when the CLI is available. Compare decoded and discovered counts, skipped links, alpha halos, fake transparency, clipping, silence and sample rates. An all-opaque alpha channel alone does not prove a defect. Otherwise record pixel and audio checks as manual or pending.
