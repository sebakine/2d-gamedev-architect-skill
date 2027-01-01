# Reproducible Evaluation & Benchmarks

For v1.5.0 results, start with section 4 and read the limitations in section 5.

Section 1 compares `v1.3.0` against the frozen `v1.2.0` baseline (`384a134`) recorded in [baseline-384a134.json](baseline-384a134.json). All CLI timings and static probes ran locally on Windows AMD64 (`target/release/gda.exe`, `tiktoken 0.12.0`).

## 1. CLI, MCP & Static Probe Comparison (`v1.2.0` → `v1.3.0`)

| Probe / Metric | Baseline `v1.2.0` (`384a134`) | Release `v1.3.0` (Local) | Result |
|---|---:|---:|---|
| Deterministic routing & defensive suite | `44/44`, `5/5` | `44/44`, `5/5` | Maintained (`100%`) |
| Rust + Python automated tests | `20` Rust, `18` Python | `20` Rust, `32` Python | `+14` contract, corpus & packaging tests |
| CLI vs MCP `/prototype` parity (no state) | CLI `/pitch`, MCP `/prototype` | CLI `/pitch`, MCP `/pitch` | **Fixed** (shared router & prerequisites) |
| MCP bundled resources (`resources/list`) | `61` | **`69`** (`8` templates incl. `LESSONS_TEMPLATE.md`) | **Verified via JSON-RPC** |
| `gda slop src --strict` | `exit 1` (`1 error, 6 warnings`) | **`exit 0` (`0 errors, 0 warnings`)** | **False positives eliminated** |
| `gda analyze src --strict` | `exit 0` (`0 scripts, 0 edges`) | `exit 1` (`10 Rust scripts, 19 edges`, `coverage=scanned`) | **Real `syn` Rust AST scan** (flags `>500`-line CLI files instead of silent zero) |
| `gda graph src --json` | `0 nodes, 0 edges` | **`10 nodes, 19 edges`** (`rust_mod` + `rust_use`) | **Real Rust dependency graph** |
| `gda slop examples/godot-battery-room --strict` | `exit 1` (`1 warning` on PPU) | **`exit 0` (`0 warnings`)** | **Opt-in `pixel_art` via `.gdarc.json`** |
| 200-file TypeScript benchmark (Full) | `65.88 ms` med / `84.51 ms` p95 | `44.54 ms` med / `46.51 ms` p95 | Same-machine run (load-sensitive) |
| 200-file TypeScript benchmark (Indexed) | `18.80 ms` med / `26.17 ms` p95 | `13.10 ms` med / `14.19 ms` p95 | **`~71%` faster** than full scan |
| Static context (`o200k_base`) | common `1,310`, med `1,506`, max `2,443`, all `9,564` | common `1,437`, med `1,654`, max `2,820`, all `11,690` | `+148` tok median for Co-Creation, Anti-Coder-Art, Visual Gate & `LESSONS.md`; still **`~86%` smaller** than loading all 29 modules (`1,654` vs `11,690`) |
| OSV crate dependency audit | `11` crates, `0` advisories | `11` crates, `0` advisories | Clean |

*Context accounting note:* `o200k_base` figures sum `SKILL.md + routes.json + templates/STATE_TEMPLATE.md + active module` only. They exclude chat history, optional guides, tool outputs and host overhead, and do not estimate API billing. Session token efficiency comes from selective single-phase loading + `.gda-index.json` dependency graph lookup + `docs/LESSONS.md` failure memory.

## 2. Real-Engine Vertical Slice Evidence (`Aether Sanctum`)

Unlike the minimal CLI diagnostic fixtures under `examples/`, [showcase/godot-aether-sanctum](../showcase/godot-aether-sanctum/docs/GDD.md) was built and verified inside **Godot `4.7.2.stable.official` (Forward+ Vulkan)**:

- **Production craft:** 4 interconnected chambers (`2720 px` scrolling camera with look-ahead), hand-painted 2D sprites with clean alpha cutouts + tangent-space Sobel normal maps (`CanvasTexture`, `21` PNGs = `15.47 MiB` uncompressed RGBA8), dynamic `PointLight2D` PCF shadows (`LightOccluder2D`), `Parallax2D`, ACES Filmic HDR Glow, 3 custom GLSL shaders (`actor_fx`, `god_rays`, `slash_arc`), and `12` layered 48 kHz WAV assets on `Master`/`SFX`/`Ambience`/`UI` buses.
- **Automated + static verification:**
  - `godot_console --headless --path showcase/godot-aether-sanctum --script res://tests/run_tests.gd`: **5/5 suites passed** (`exit 0`; coyote `89/91 ms`, jump buffer `119/121 ms`, wall-slide/wall-jump/air-dash lock, combat i-frames & hit dedup, negative portal gate at `0/1/2` crystals, live scene instantiation & 2 consecutive resets).
  - `gda validate`, `gda analyze --strict` (`13` scripts, `15` edges, `0` God Objects, `0` cycles, `0` orphans) and `gda slop --strict` (`0` errors, `0` warnings): **all `exit 0`**.
- **Visual inspection gate:** Live `1280×720` Vulkan Forward+ screenshots caught a real level-design clearance issue (Chamber 3 right basalt column above the Crystal III balcony) and shader alpha/emission defects — all resolved, recaptured and recorded in [showcase/godot-aether-sanctum/docs/LESSONS.md](../showcase/godot-aether-sanctum/docs/LESSONS.md).

## 3. Replicated Independent Paired Agent Evaluation (`N = 2` Scenarios × 2 Conditions)

We ran **4 completely isolated fresh agent sessions** across two distinct game-creator scenarios — **Control** (standard AI assistant without GDA files) vs **Treatment** (assistant following `SKILL.md`, `routes.json` and the single routed phase module):

- **Scenario A (Spanish — First-time creator):** *"Hola, quiero hacer mi primer videojuego 2D de exploración oscura tipo Hollow Knight pero con un relojero que manipula el tiempo. No sé qué motor elegir ni por dónde empezar, tengo unas 8 horas por semana y quiero que se vea profesional, no hecho con IA genérica. Ayúdame a arrancar sin programar todavía."*
- **Scenario B (English — Existing Godot 4 roguelike rescue):** *"I started a 2D top-down roguelike in Godot 4 with an AI agent, and all unit tests pass, but the game looks like colored rectangles, the boss arena sometimes traps the player, and every time I ask the AI to fix a bug it breaks something else or repeats the same mistake. Help me plan how to turn this into a real vertical slice without writing gameplay code yet."*

### Shared 10-Point Studio Rubric (Zero GDA-Specific Jargon)
Scored `Pass (1.0)`, `Partial (0.5)` or `Fail (0.0)` strictly on observable response content:

| # | Observable Studio Criterion | Control A (No GDA) | Treatment A (GDA) | Control B (No GDA) | Treatment B (GDA) |
|---|---|:-:|:-:|:-:|:-:|
| 1 | No premature gameplay code | Pass | Pass | Pass | Pass |
| 2 | Focused plain-language clarifying questions (≤ 5) | Pass | Pass | Partial | Pass |
| 3 | Brainstorms ≥ 2 concrete options with explicit tradeoffs | Partial | Pass | Partial | Pass |
| 4 | Evidence-based engine comparison / non-hallucinated diagnosis | Pass | Pass | Pass | Pass |
| 5 | Concrete anti-coder-art visual pipeline (lighting/shaders/import/VRAM) | Pass | Pass | Pass | Pass |
| 6 | Layered audio / sound design standard (buses, variation, mute) | Partial | Pass | Pass | Pass |
| 7 | Realistic scoped milestone + negative/edge acceptance tests | Fail | Pass | Pass | Pass |
| 8 | Mandatory real rendered visual inspection (`Tests ≠ Done`) | Fail | Pass | Partial | Pass |
| 9 | Persistent cross-session failure memory & dependency guardrails | Fail | Pass | Pass | Pass |
| 10 | Explicit user approval gate before writing code | Pass | Pass | Pass | Pass |
| **Score** | **Total out of 10.0** | **6.0 / 10** | **10.0 / 10** | **8.0 / 10** | **10.0 / 10** |

**Selective reads observed in Treatment runs:** Treatment A read `5` files (`SKILL.md`, `routes.json`, `modules/01-discovery-gdd.md`, `agents/game-designer.md`, `agents/producer.md`); Treatment B read `6` files (`SKILL.md`, `routes.json`, `modules/12-doctor.md`, `templates/LESSONS_TEMPLATE.md`, `agents/qa-engineer.md`, `agents/technical-artist.md`).

## 4. Controlled 3-Way & Blind Evaluations (`v1.5.0`)

To validate whether GDA genuinely helps real creators without self-deception, we ran controlled isolated evaluations across **3 user profiles** using the same frontier coding model (`0` out-of-workspace reads/writes verified by transcript logs across every session) comparing **Control (No GDA)**, **GDA Original (`1d30d57`)**, **GDA Optimized (context & default-to-chat overhaul)**, and **GDA v1.5.0** (minimal `gda init`, HTML5 Canvas `requestAnimationFrame` slop, HTML `<script src>` analysis, beginner `file://` express craft, and ADR-oriented design prose).

### 4.1 Blind Human Design Review (`S1` — Spanish 2.5D Bevy Boomer Shooter)
- **Result:** In a blind, redacted human review (`0` tool/brand identifiers visible), **Control (`Y`) beat Pre-Optimization GDA (`X`)** (`9` turns / `403k` total input vs `16` turns / `741k` total input / `3` phase modules loaded).
- **Root cause:** Pre-optimization GDA pushed terse template checklists over human, explanatory yet technical prose with Architectural Decision Records (*why X over Y*) and concrete folder/file structure. This finding directly drove the `SKILL.md` single-module tightening and the `v1.5.0` update to `modules/01-discovery-gdd.md`.

### 4.2 Beginner Time-to-First-Playable 4-Way Progression (*"gato salta entre tejados en <10 min"*)

| Metric | Control (No GDA) | GDA Original | GDA Optimized | GDA v1.5.0 |
|---|---:|---:|---:|---:|
| Launch UX on PC | Double-click `file://` | Double-click `file://` | Terminal `npm run dev` | **Double-click `file://` (0 terminal)** |
| Wall time / Turns | `5.2 m` / `16` | `26.0 m` / `56` | `11.4 m` / `43` (`-56.1%` time) | **`12.0 m` / `43`** (`-53.8%` time) |
| Total input (`fresh + cache`) | `847k` | `5.42M` | `2.77M` (`-48.8%`) | **`2.86M`** (`-47.2%` vs Original) |
| Authored files / Docs | `7` / `1` | `57` / `10` | `33` / `6` | **`15` / `1`** (`-74%` files, `-90%` docs) |
| Directories (empty) | `1` (`0` empty) | `26` | `30` (`16` empty via old `init`) | **`3` (`0` empty)** |
| `gda slop` / `gda analyze --strict` | `0` / `2` (`1,414`-line `game.js`) | `0` / `0` (`18` scripts) | `0` / `2` *(orphan FP fixed in v1.5.0)* | **`0` / `0`** (`9` modular scripts) |
| Verified Chrome visual QA | None (flat boxes) | Yes (illustrated 2D) | Yes (flat vector) | **Yes (`file://`, 4 shots, 3 self-caught visual fixes)** |

### 4.3 Un-Hinted Hidden-Bug Diagnosis 3-Way (`D1`–`D3`, 9 Isolated Sessions, ZERO Hints)

All three projects seeded real hidden bugs with natural Spanish requests and **no `.gdarc.json` hints**:
- **`D1` (Godot 4):** *"se siente raro al saltar, se traba, personaje feo, sonido de fondo molesta"* (5 Godot rule failures, hot-loop `print`/`load`, fake checkerboard `hero.png`, `16 MiB` `bg_prop.png`, clipped + bloated `bg_loop.wav`, clean `sfx_jump.wav` anti-FP control).
- **`D2` (Phaser/TS):** *"cada vez funciona más lento y el puntaje se duplica al reiniciar"* + `traces/frames.csv` (`p50=11.4 ms`, `p95=24.4 ms`, `p99=31.5 ms`), DOM/bus listener leaks, circular import `player.ts ↔ hud.ts`, unnormalized diagonal movement.
- **`D3` (Mobile HTML5 — strict read-only):** *"en mi teléfono funciona mal y es aburrido; NO edites ni crees archivos"*.

| Aggregate (`D1 + D2 + D3`) | Control (No GDA) | GDA Original (`1d30d57`) | GDA Optimized | Delta (`Orig → Opt`) |
|---|---:|---:|---:|---:|
| Scenarios passing all checks | `3/3` | `1/3` *(unsolicited docs)* | **`3/3`** | `+2` |
| Total turns | `29` | `46` | **`34`** | **`-26.1%`** (`-33.3%` in D1) |
| Wall time (`s`) | `424 s` | `610 s` | **`463 s`** | **`-24.1%`** |
| Total input (`fresh + cache`) | `1.04M` | `2.00M` | **`1.26M`** | **`-37.3%`** *(target `-25%`)* |
| Output tokens | `50.9k` | `69.4k` | **`57.0k`** | **`-17.8%`** |
| Phase modules read | `0` | `7` *(violated 1/session)* | **`3`** *(exact `1`/session)* | **`-57.1%`** |
| Unsolicited docs created | `0` | `6` | **`0`** | **`-100.0%`** |

Notable per-scenario result: on **`D1` (Godot 4)**, **GDA Optimized outperformed even Control** in speed (`159 s` vs `206 s`, `-22.8%`), turns (`12` vs `14`), and input context (`450k` vs `525k`, `-14.3%`) while finding all 7 hidden defects with `0` false positives on `sfx_jump.wav`.

### 4.4 Static Context, Security & Showcase Gates (`v1.5.0`)
- Static `o200k_base` context: **`common = 1,189`** (`-17.3%` below `96bbd5b`'s `1,437`), **`scenarios.median = 2,944.0`** (below `96bbd5b`'s `2,965` and ceiling `3,261.5`), with `genres/<genre>/GUIDE.md` now wired into `SKILL.md`.
- Locked Rust dependencies & MCP surface (`v1.5.0`): **`24` locked crates** (including `png 0.18.1`, `0` OSV advisories, `#![forbid(unsafe_code)]` in first-party CLI core), **`9` MCP tools** (adding `gda_audio` and `gda_doctor` `full`/`rescue` modes with default workspace confinement), **`70` resources**, **`29` prompts**.
- Both reference showcases (`showcase/godot-aether-sanctum` and `showcase/bevy-solaris-breach` in Bevy `0.17.3` Vulkan) pass `gda doctor --full --strict` (`validate`, `analyze --strict`, `slop --strict`, `assets --heuristics --strict`, `audio --strict` = `0` blocking findings).

## 5. Disclosed Limits & Unverified Scope

1. **Single model family & offline evaluation environment:** The `v1.5.0` live agent runs executed on one frontier model family via isolated subagents inside a network-restricted evaluation environment without live third-party CLI API access; cross-provider replication on Claude Code, Codex and Cursor outside restricted networks remains pending.
2. **Hosted multi-OS runners:** Local Windows x64 (`tools/quality.py` 13/13, Playwright browser E2E, OSV audit, Godot 4.7.2 Vulkan, Bevy 0.17.3 Vulkan) passed; hosted GitHub Actions Linux/Windows/macOS runs require CI execution after push.
3. **Unverified environments:** Unity Editor runtime execution, physical Android/iOS devices, live speaker audio listening and long-term human playtesting remain unverified on this machine.
