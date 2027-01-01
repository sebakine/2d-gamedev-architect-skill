# /pitch — from idea to first play

## Smart Discovery

Follow the creator's language, theme, constraints and prior answers. For mixed design, architecture and art requests stay here. Lead with unresolved tradeoffs for experts.

- No idea yet? Offer two actions in one scene. Recommend one and ask one question. Example in Spanish: “Un faro se apaga. ¿Prefieres guiar barcos con una luz o explorar la costa buscando combustible? Empezaría con la luz porque puedes jugar con un dedo.”
- With a theme, find the repeated action. For a clear genre use only First play in `genres/<genre>/GUIDE.md` (MCP `gda://genre/<genre>`) when helpful. For hybrids follow the dominant action. When unsure or unsupported, offer a choice tied to the theme instead of forcing a genre.
- Ask one missing decision at a time, at most three before proposing. Skip answered questions. Explain what changes on screen. Avoid jargon for beginners.

## Smart Defaults

If the user delegates or is unsure, propose immediately. Label assumptions adjustable. Prefer one scene, one action, readable feedback and instant retry. For touch show a thumb control. For offline desktop without setup suggest self-contained HTML with styled visuals and sound after input. Preserve chosen engines, accessibility and time limits. Genre examples never impose scope.

## Game Brief

Give one short proposal in chat, at most one page. Separate confirmed facts from suggestions.

1. Promise — audience, main action and intended feeling.
2. Opening — first ten seconds, control, decision and visible response.
3. Round — obstacle, goal, ending and retry. For open play use a milestone and return path instead of inventing a loss.
4. Creative Direction — up to three principles connecting play, visuals and sound. For calm fishing let the float ripple and chime on a bite, without a countdown. Keep the cue readable muted.
5. Scope — target, known time, smallest playable content and one feature to defer.
6. Proof — one observable success and one boundary check. Mark untested claims.

Stop for ideas or a brief alone. Save only on request using the chosen destination or GDD template. Delegating choices does not approve coding. Ask once before building unless explicitly approved.

## First Game — standalone only

With approval and an empty destination, build here without extra modules or planning files. One loop owns rules and resets. Input sends actions, rendering reads state. Open offline, inspect a frame, try input, reject early wins, reach each ending and restart twice checking for duplicate events. Give file, first move, expected response, retry, one feel question and manual checks for untested behavior. Stop. For existing games retain engine and normal implementation gates.

## Engine and production for detailed designs

If undecided or asked, recommend one engine tied to the intended experience, target and art. Explain the tradeoff.

- Godot 4 — fast scene iteration and 2D lights for atmospheric platformers, heavier web export.
- Phaser / KAPLAY — share an arcade or puzzle game by URL, account for browser audio and memory limits.
- Unity — mature profiling, mobile SDKs and URP for multiplatform development, heavier builds and licensing considerations.
- Bevy (Rust) — code-first ECS for dense simulations, longer builds and fewer visual editing tools.

Pair the engine choice with an explicit **Visual & Audio Track** (**Artisan Pixel-Art** vs **Lit Hand-Painted 2D/2.5D** vs **Stylized Vector**) and asset sourcing strategy (image-gen + cutout/normal-map pipeline, licensed studio packs, or custom art).

## Scope check, GDD & explicit approval gate
Score candidate mechanics against weakest device, input count, animation cost, persistence and external dependencies (`0` proven, `1` uncertain, `2` blocked). Defer blocked mechanics and reserve 25% of available hours for integration, visual polish and testing.

For a requested design document, write in clear, human, explanatory yet technical prose (never dry keyword checklists) in `docs/GDD.md`. When architecture is requested alongside design, include concise Architectural Decision Records (why X over Y) and the concrete project folder/file layout. For discovery alone, keep the proposal in chat.
- **Promise** — one sentence naming audience, core verb and tension.
- **Loop** — input → decision → consequence → readable feedback → retry or advance.
- **Visual & Audio Direction** — art track, camera mode (fixed vs scrolling), lighting/shader bar, asset source and audio mood.
- **Slice** — playable scope, start, challenge, ending or milestone, return path and supported inputs.
- **Targets** — engine/version, build platform, viewport, frame budget and weakest device.
- **Acceptance** — observable pass/fail scenarios, including a **negative acceptance test** for every gated action before its prerequisite is met (attempted action, unchanged state, observable rejection).
- **Cost and cuts** — cadence (`jam`, `slice`, `milestone`, `maintenance`), hours, top risk experiment with fallback, and deferred features.

Trace each ending or an open-play milestone and return without inventing mechanics. Present the proposed GDD and options to the user and **wait for explicit approval** before locking `Engine`, `Target`, `Genre`, `Loop`, `Slice` and `Language` and advancing to `/plan`. Persist decisions only with agreed tracking.
