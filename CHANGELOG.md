# Changes

## Unreleased

- **Website:** One continuous animated night from the rooftop to the camp, with constellations that draw as you scroll. Lumen follows the page and lights the card you point at. Added example requests checked against the CLI, shortened the page and kept pause, reduced-motion and no-JavaScript support.
- **Self-contained skill folder:** Moved the skill from the repository root to `skills/2d-gamedev-architect-skill/`, keeping its name. `npx skills add` now copies 81 files instead of the whole repository. Install with `--skill 2d-gamedev-architect-skill`, because the repository also holds the `gda` copy packaged for the Claude plugin. Links to the old root paths (`modules/`, `genres/`, `SKILL.md`) change.

## 1.5.0

- **Security Hardening & Supply-Chain Integrity (`src/walk.rs`, `src/mcp.rs`, `src/main.rs`, `.github/`):**
  - Enforced `#![forbid(unsafe_code)]` across the first-party Rust CLI core (plus `build.rs` and `process::Command` checks in `.github/workflows/security.yml`).
  - Confined `gda mcp` to the active workspace directory by default (`--workspace DIR` / `--allow-any-root`), fixed JSON-RPC stream framing recovery after oversized (`>1 MiB`) lines, aligned JSON-RPC 2.0 notification handling, and wrapped untrusted `STATE.md` / `goal` payloads in explicit delimiters inside `prompts/get`.
  - Extracted shared `src/walk.rs` blocking symlinks and Windows NTFS directory junctions (`0x400`, while tolerating OneDrive placeholders) plus `.take(LIMIT + 1)` bounded reads across all commands (`analyze`, `slop`, `assets`, `audio`, `state`, `init`, `install`, `project`, `report`, `frames`).
  - Pinned CI Python dependencies with SHA-256 hashes (`requirements-ci.txt --require-hashes`), enabled Dependabot for `cargo` and `pip`, added tag-vs-`Cargo.toml` verification in `tools/consolidate.py`, added subprocess timeouts and safe ZIP extraction across `tools/`, and retired obsolete/broken helper scripts (`tools/sync_claude_plugin.py`, `tools/benchmark_agents.py`, `tools/eval_suite.py`, `scripts/install.py`).
- **Unified Triage (`gda doctor --full` / `--rescue`), MCP `gda_audio` & Multi-Platform Packaging:**
  - Added `gda doctor [ROOT] [--full | --rescue] [--strict] [--json]` (and `full`/`rescue` modes in MCP `gda_doctor`) composing `doctor + analyze + slop + assets --heuristics + audio` in one pass, with blast-radius strangler extraction ordering and pure-filesystem `.git`/test readiness checks in `--rescue`.
  - Exposed **`gda_audio`** as the **9th local MCP tool** (9 tools, 70 resources, 29 prompts), added `audio`/`audio-strict` inputs to `action.yml`, added `gda mcp config --host windsurf`, added descriptive `gda --help`, and added cross-compiled native Apple Silicon (**`aarch64-apple-darwin`**) target packaging in `.github/workflows/release.yml`.
  - Added Vanilla HTML5 Canvas (`index.html` + `<canvas>`/`*.js`) engine detection and unblocked `/lite` and `/refactor` on existing games without `docs/STATE.md`.
- **Scanner Precision & Reliability Fixes (`src/assets.rs`, `src/audio.rs`, `src/slop.rs`, `src/architecture.rs`, `src/analyze.rs`, `src/report.rs`, `src/state.rs`, `src/install.rs`):**
  - Fixed PNG `reader.finish()?` validation under raster heuristics + zero-copy RGBA8 reuse + `--heuristics` flag; fixed 8-bit unsigned PCM clipping detection and full 16-byte `WAVE_FORMAT_EXTENSIBLE` GUID validation; fixed SARIF `startLine >= 1`; switched `analyze` docs/scenes to lossy UTF-8 and retry-tolerant `gda watch`; fixed JS/TS ASI `update(` false positive, double `lex_strip`, `move_and_slide(` word boundary, nested `project.godot`, C# `Systems.*`, `where T : class`, verbatim `@"..."` strings, and `from` string matching; switched `state init` to portable `create_new` and `install` to `dest.parent()` staging with extra-file verification.
- **Context & Behavior Optimization (`SKILL.md`, modules, `agents/`):** Reduced `SKILL.md` from `993` to `722` tokens and static `o200k_base` common context to `1,189` tokens (`scenarios.median = 2,944.0`), wired `genres/<genre>/GUIDE.md` into `SKILL.md`, resolved `Default to chat` and optional-roles contradictions across modules, added Bevy ECS to `/arch` and Track C Vector to `/art`, fixed corrupted text in `agents/shader-vfx-artist.md`, and stripped `# BUG:` / `.gdarc.json` spoilers from `tools/ab_benchmark.py`. Verified via 3-way & blind evaluations (`-37.3%` context, `-26.1%` turns, `-100%` unsolicited docs vs earlier GDA; see [docs/evaluation.md](docs/evaluation.md)).
- **Native Rust CLI Expansions (`src/init.rs`, `src/audio.rs`, `src/slop.rs`, `src/analyze.rs`, `src/assets.rs`):**
  - Added native Rust workspace scaffolder `gda init --engine <godot|unity|web|bevy> [--layered]` (and synced `scripts/init_project.py`) with a minimal 3-folder default (0 empty layered dirs) and opt-in `--layered`, rejecting conflicting web/Bevy engine markers before writing.
  - Added zero-dependency WAV audio auditor `gda audio [ROOT] [--json|--sarif] [--strict]` (`GDA-AUDIO-001..007`, including IEEE Float 32/64 `NaN`/`Inf` rejection and bounded reads).
  - Added PNG quality heuristics to `gda assets` (`GDA-ASSET-005` fake transparency, `GDA-ASSET-006` alpha halo, `GDA-ASSET-008` pixel-art palette cap) and exposed `gda_assets` and `gda_audio` via local MCP.
  - Expanded `gda slop` to **12 deterministic rules** (adding `godot-hot-loop-load`, `unity-hot-loop-lookup`, `web-hot-loop-listener`, `web-hot-loop-alloc`, `bevy-hot-loop-load`, plus vanilla HTML5 `requestAnimationFrame` loop detection).
  - Upgraded `gda analyze` to recognize `<script src="...">` references in `.html` files and exempt `*.config.*` and `tests/`/`test/` helper scripts from orphan-script warnings.
- **2.5D Boomer Shooter Showcase, 70 MCP Resources & Deepened References:** Added playable **SOLARIS BREACH** (`showcase/bevy-solaris-breach`, Bevy `0.17.3` Rust Vulkan verified, `5/5` tests, `0` strict CLI findings), added the 13th genre `genres/boomer-shooter-25d/GUIDE.md` (`9` tools, `70` MCP resources, `29` prompts), deepened all 6 `references/*.md` guides, and refreshed the landing page with original pixel-art studio artwork (`assets/branding/hero-studio.jpg`).
- **Hybrid Licensing & Scope Guard:** Added explicit `Not for ...` guard in `SKILL.md` and migrated Core license to **Apache-2.0** + `NOTICE`, while governing showcases and showcase media under `showcase/LICENSE-SHOWCASE.md` (All Rights Reserved · Non-Commercial Showcase; prior releases `<= v1.3.0` and the frozen Claude Directory snapshot remain unchanged).

## 1.4.0-rc.1 (private candidate)

- Add a read-only Rust PNG audit with alpha coverage, directory-specific rules, byte limits, JSON and SARIF. The existing architecture scan still uses headers only.
- Add optional English and Spanish phrase matching to `gda next ROOT --intent TEXT`. Ambiguous requests can be declined. Project state and prerequisites still apply.
- Include the [engine evidence matrix](skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md), version-specific guidance, visual checks and export and release checklists. Preserve the 7-tool, 69-resource and 29-prompt MCP interface.
- Update the bilingual setup guides and site. Distinguish the public 1.3.0 downloads from local development builds.
- Verify portable payloads across matrix candidates before producing final checksums. Hosted builds and provenance verification remain pending.

The Claude Directory submission has a separate version and approval process. This candidate does not update that submission.

## 1.3.0

- **Studio Co-Creation, Anti-Coder-Art & Cross-Discipline Gate**: Upgraded `SKILL.md`, `/pitch`, `/plan`, `/art`, `/prototype`, `/qa`, `/review`, `/debug`, and `/review-loop` so new games open with plain-language brainstorming (2–3 concrete options + evidence-based engine recommendation across Godot 4, Unity, Phaser/KAPLAY and Bevy + explicit user approval before code), enforce an Anti-Coder-Art visual/audio pipeline (Pixel-Art vs Lit Hand-Painted 2D/2.5D with normal maps, lighting, shaders and 48 kHz audio buses), and require real rendered engine screenshot inspection (`Tests ≠ Done`).
- **Failure Memory (`docs/LESSONS.md`) & Expanded MCP (`69` resources)**: Added `templates/LESSONS_TEMPLATE.md` to `runtime-files.txt`, `scripts/init_project.py`, and `gda mcp` (`7` tools, `69` resources including all `8` templates, `29` prompts) paired with `.gda-index.json` dependency lookup to prevent recurring bugs across sessions.
- **Unified CLI/MCP Routing & Atomic State Hardening (`src/state.rs`, `src/project.rs`, `src/mcp.rs`)**: `prompts/get` now shares exact prerequisite and conflict routing with `gda next`; removing any key from `Locked` requires per-key `--unlock`; staged `.STATE.md.pending` writes recheck original content and handle transient Windows rename locks.
- **Rust/Bevy AST Analyzer & Precision Upgrades (`src/rust_scan.rs`, `src/analyze.rs`, `src/slop.rs`, `src/main.rs`, `src/report.rs`)**: Added `syn`-based Rust `.rs` static `mod`/`use` dependency & cycle analysis with explicit `coverage` reporting; eliminated false positives in `gda slop` (comment/string stripping, real Bevy `Query` AST checks, opt-in `pixel_art` and configurable `slop_rules` in `.gdarc.json`); nested Godot root resolution; RFC-4180 CSV support in `gda frames`; and SARIF export filtering out resolved `verified` findings.
- **Hardened GitHub Action & Packaging (`action.yml`, `tools/package_candidate.py`, `packaging/`)**: Composite Action preserves `findings` and SARIF outputs on strict failure, supports optional `slop`/`index` inputs, and pins all workflow actions by commit SHA. Added deterministic ZIPs, `gda-skills-standalone.zip` for direct host/Windsurf extraction, `SHA256SUMS.txt` verification, and parameterized Scoop/Homebrew templates replacing static placeholders.
- **Deepened Guides & Playable Godot 4.7 Showcase**: Upgraded all 12 genre guides (with Bevy notes and domain invariants), all 12 specialist profiles, 6 core modules, flexible delivery cadences (`jam`, `slice`, `milestone`, `maintenance`), 5 technical references, and added [showcase/godot-aether-sanctum](showcase/godot-aether-sanctum/docs/GDD.md) — a verified 4-chamber lit normal-mapped Metroidvania vertical slice with `5/5` headless tests and `0` strict `gda` findings, plus [docs/evaluation.md](docs/evaluation.md).

## 1.2.0

- **Deterministic GameDev AI-slop detector (`gda slop` & MCP tool `gda_slop`)**: Flags Godot 3 legacy APIs (`KinematicBody2D`, `yield()`, `move_and_slide(velocity)`, string `.connect()`), Unity mixed Input Systems and hot-loop `Find`/`FindObjectOfType`, hot-loop debug logging (`print`/`Debug.Log`/`console.log`/`println!`), frame-rate dependent motion without `delta`, Godot pixel-art blur traps, and Bevy `Query::single().unwrap()` panics.
- **Scene & dead-code precision (`gda analyze`)**: Detects broken Godot `.tscn` `[connection]` signal handlers missing from target `.gd` scripts and flags unreferenced orphan scripts.
- **Full 12-specialist AAA studio**: Added `sound-designer`, `shader-vfx-artist`, `systems-designer`, and `ui-ux-designer` (still loaded 1 per turn to preserve token budgets; `gda mcp` now serves 7 tools, 61 resources, and 29 prompts).
- **Bevy (Rust) engine + 2.5D / HD-2D depth**: Added `engines/bevy/GUIDE.md`, automatic `Cargo.toml` Bevy detection, `Engine=bevy` state parity, and `references/25d-depth.md`.
- **Security hardening**: Added prompt-injection data-only boundaries in `SKILL.md`, anti-hallucination rules in all 5 engine guides, symlink rejection in `gda state`, directory/file caps (`MAX_DEPTH=32`, `MAX_FILES=20,000`), and 1 MiB JSON-RPC line limits in `gda mcp`.
- **Ecosystem & visual onboarding**: Added clean `plugins/gda` subfolder for Claude Code Directory (7/7 checks passing), `gemini-extension.json`, Antigravity `plugin.json`, `.agents/plugins/marketplace.json` for Codex, redesigned bilingual READMEs, and an Impeccable/Hallmark-verified landing page.

## 1.1.0

- **Complete MCP server (`gda mcp`)**: Added 56 MCP Resources (`gda://skill`, `gda://routes`, `gda://state`, 29 phase modules, 4 engine guides, 12 genre guides, 8 specialist profiles), 4 URI templates, 29 native MCP Prompts (`prompts/list`, `prompts/get`) and `gda mcp config --host <claude|cursor|antigravity|codex|generic>`.
- **Dependency graph & live watch (`gda graph`, `gda watch`)**: Export local script graphs as Mermaid (`--mermaid`), Graphviz DOT (`--dot`) or JSON (`--json`), and continuously watch projects using `.gda-index.json`.
- **Reusable GitHub Action (`action.yml`)**: Composite Action for running `gda validate`, `gda analyze --index --strict` and optional SARIF report export in any 2D game repository.
- **Analyzer v2 & Unity parity**: Added `tsconfig.json` `baseUrl`/`paths` alias resolution, Unity `.unity`/`.prefab` GUID cross-checking against `Assets/**/*.meta`, uncompressed `.wav` audio budget checks (`max_audio_mib` in `.gdarc.json`), `examples/unity-tile-puzzle/`, and `tools/benchmark_agents.py`.

## 1.0.0

First stable release of GameDev Architect (GDA).

- **Static analyzer & project config (`src/architecture.rs`, `src/analyze.rs`)**: Added a comment- and string-aware lexer (handles `/* ... */`, `//`, `#`, string literals, word-boundary responsibility checks, multiline JS/TS imports), C# `namespace`/`using` cycle detection, Unity orphaned `.meta` detection, `.gdarc.json` per-project configuration (`max_lines`, `max_texture_mib`, `god_object_threshold`, `ignore_dirs`), and `.gda-index.json` (`schema: "gda-v1"`) with automatic legacy rebuild and buffered I/O.
- **CLI & CI/CD (`src/main.rs`, `src/state.rs`, `src/report.rs`)**: Added `gda state init|get|set` with atomic writes and `Locked` key enforcement, `gda analyze --strict` CI gate, `gda report --sarif` (SARIF v2.1.0) and clean Markdown tables, `gda frames --json --column` for multi-column CSV traces, per-subcommand `--help`, and `gda completions <bash|zsh|powershell>`.
- **Local MCP server (`src/mcp.rs`)**: Added `gda mcp` (JSON-RPC 2.0 over stdio) exposing `gda_next`, `gda_doctor`, `gda_read_state`, `gda_update_state`, `gda_analyze` and `gda_report`.
- **Schemas, parity tests, evals, examples & provenance**: Added `schemas/*.schema.json`, `tests/test_parity.py` (Rust↔Python parity), expanded `tests/evaluations/scenarios.md` (12 scenarios) + `tools/eval_suite.py`, reference projects under `examples/godot-battery-room/` and `examples/phaser-dash-arena/`, and SHA-256 checksums + GitHub build provenance attestation in `.github/workflows/release.yml`.
- **Security & dependency audit**: Added `tools/check_advisories.py` (OSV query for `Cargo.lock`, 11 locked crates, 0 advisories).
- **Upgrade & real-project verification**: Added `tools/check_upgrade.py` (verified `v1.0.0-rc.9` → `1.0.0` across all 6 hosts with backup/restore) and `tools/check_projects.py` (read-only Godot/Unity checks), plus local Godot `4.7.2.stable` headless verification.
- **Plugin & marketplace readiness**: Validated `gda-plugin-claude.zip` with `claude plugin validate` (all 9 skills passing) and updated compatibility, quality and bilingual documentation.

## 1.0.0-rc.9

Adds reproducible CLI evaluations, context accounting, paired scan timings and local agent trace checks. Discovery now requires negative tests for gated actions and holds ambiguous win conditions for confirmation.

## 1.0.0-rc.8

Adds six review and maintenance routes, a shared evidence format, and Rust consolidation with severity ordering, revision checks and machine-readable output.

## 1.0.0-rc.7

Local plugin previews for four hosts, eight selectable specialist skills and a read-only Rust phase recommender. Existing directory installations retain their original name.

## 1.0.0-rc.6

Adds local dependency cycle detection, responsibility markers, PNG memory estimates, explicit design references, Markdown reports and opt-in incremental script indexing.

## 1.0.0-rc.5

Native offline skill installation, reversible updates and removal, host discovery and project inventory. CI builds platform archives with license notices.

## 1.0.0-rc.4

Rust CLI with read-only engine detection, state validation, JSON diagnostics and embedded routes. Frame pacing remains available. Python still handles installation and initialization.

## 1.0.0-rc.3

Adds Claude Code and Codex installation targets, shared-directory checks, evidence-based design review, static bilingual pages and machine-readable discovery metadata. Keeps all three CI platforms.

## 1.0.0-rc.2

New GDA identity and bilingual setup instructions. Retires prototype games and adds a dependency-free Rust CLI for frame pacing. The portable ZIP keeps Python setup tools separate from the optional Rust build.

## 1.0.0-rc.1

Introduces GDA branding, 23 routes, eight roles, four engine guides, twelve genre guides, a slim installer, state checks, project diagnostics, two browser games, one Godot room and a Unity scene recipe. Adds bilingual web navigation and CI. Existing games should preserve their state and add Framework=undecided if absent.

## Initial snapshot

Nine design and production phases, a Python initializer and bilingual guides.
