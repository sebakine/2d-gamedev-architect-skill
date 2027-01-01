# /pitch — co-create, recommend with evidence, and get approval

Roles: `game-designer` + `producer` (+ `technical-artist` for visual direction). Read `Locked` in the project state file and lessons log under `docs/` first. Extract everything the user already provided; never jump straight to code.

## Step 1 — Plain-language discovery & brainstorming (zero jargon)
Ask up to three focused, human questions when details are still open:
1. **Player fantasy & core pull**: What does the player feel and repeatedly do, what makes a run succeed or fail, and what 1–2 games capture the vibe you want?
2. **Where it lives & visual mood**: Desktop, mobile or instant browser play? Hand-painted/lit 2D, artisan pixel-art, stylized vector, or 2.5D?
3. **Time & cadence**: Solo jam (24–72 h), playable vertical slice (1–2 weeks), multi-week milestone, or patching an existing game?

Never just passively record a generic prompt. Propose **2–3 concrete creative directions** with distinct mechanical twists and clear tradeoffs so the creator can choose, remix or reject before anything is built.

## Step 2 — Evidence-based engine & visual pipeline recommendation
When `Engine` is `undecided` (or the user asks for options), recommend the best-fit engine **with explicit reasons tied to their idea, platform and art direction**:

| Engine | Best fit for this idea | Concrete strengths | Real tradeoffs |
|---|---|---|---|
| **Godot 4** | Lit 2D/2.5D, Metroidvania, platformer, action-RPG, desktop/mobile | Native 2D scene tree, Forward+ `PointLight2D`/normal maps/shaders, fast iteration, MIT/zero royalties | Web export heavier than pure JS; smaller commercial plugin store than Unity |
| **Phaser / KAPLAY** | Instant shareable browser games, arcade, puzzle, web jams | Direct browser playback, fast TypeScript loop, straightforward browser E2E QA | Lighter native 2D shadow/lighting stack; browser audio/VRAM limits |
| **Unity** | Commercial 2D/2.5D, multi-platform consoles/mobile, URP pipelines | Huge Asset Store, mature profiling and mobile SDK ecosystem | Heavier editor/build times, C# boilerplate, licensing tiers |
| **Bevy (Rust)** | Code-first ECS, simulation-heavy roguelikes/bullet-hell, determinism | Rust safety, pure ECS, high entity counts, clean automated builds | No mature visual scene editor yet; longer Rust compile cycles |

Pair the engine choice with an explicit **Visual & Audio Track** (**Artisan Pixel-Art** vs **Lit Hand-Painted 2D/2.5D** vs **Stylized Vector**) and asset sourcing strategy (image-gen + cutout/normal-map pipeline, licensed studio packs, or custom art).

## Step 3 — Scope check, GDD & explicit approval gate
Score candidate mechanics against weakest device, input count, animation cost, persistence and external dependencies (`0` proven, `1` uncertain, `2` blocked). Defer blocked mechanics and reserve 25% of available hours for integration, visual polish and testing.

Write docs/GDD.md (concise, <= 1 page) with these headings:
- **Promise** — one sentence naming audience, core verb and tension.
- **Loop** — input → decision → consequence → readable feedback → retry or advance.
- **Visual & Audio Direction** — art track, camera mode (fixed vs scrolling), lighting/shader bar, asset source and audio mood.
- **Slice** — playable scope, obstacles, start, goal, loss, restart and supported inputs.
- **Targets** — engine/version, build platform, viewport, frame budget and weakest device.
- **Acceptance** — observable pass/fail scenarios, including a **negative acceptance test** for every gated action before its prerequisite is met (attempted action, unchanged state, observable rejection).
- **Cost and cuts** — cadence (`jam`, `slice`, `milestone`, `maintenance`), hours, top risk experiment with fallback, and deferred features.

Trace one win and one loss end-to-end without inventing mechanics. Present the proposed GDD and options to the user and **wait for explicit approval** before locking `Engine`, `Target`, `Genre`, `Loop`, `Slice` and `Language` in the project state file under `docs/` and advancing to `/plan`.
