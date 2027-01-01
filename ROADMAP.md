# Roadmap

## Current release [v1.5.0](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.5.0)

- 29 single-phase routes, 12 specialist studio roles, 5 engine guides (Godot 4, Unity, Phaser, KAPLAY, Bevy/Rust), and 13 genre guides.
- Persistent `docs/STATE.md` (`<= 30` lines, per-key `Locked` protection) and `docs/LESSONS.md` failure memory.
- Native Rust CLI (`doctor`, `validate`, `next`, `state`, `analyze`, `slop`, `graph`, `watch`, `report`, `frames`, `install/update/uninstall`, `mcp`) with prebuilt archives for Windows x64, Linux x64, macOS Intel and Apple Silicon + `SHA256SUMS.txt`.
- Reference Godot 4.7.2 vertical slice (`showcase/godot-aether-sanctum`) with 5 headless verification suites.
- Official Claude Plugin Directory listing (independent review track).

### Highlights

- **Security & supply-chain hardening:** `#![forbid(unsafe_code)]`, zero shell spawns (`src/` + `build.rs`), workspace-confined `gda mcp` (`--workspace` / `--allow-any-root`), JSON-RPC framing recovery, shared `src/walk.rs` blocking Windows NTFS junctions (`0x400`) + `.take(LIMIT + 1)` bounded reads, SHA-256 pinned CI dependencies (`requirements-ci.txt --require-hashes`), Dependabot for `cargo`/`pip`/`github-actions`, and `tag == Cargo.toml` validation in `tools/consolidate.py`.
- **Unified triage (`gda doctor --full` / `--rescue`), 9 MCP tools & Apple Silicon:** Single-pass `gda doctor --full` and `--rescue` (blast-radius strangler extraction order + `.git`/test readiness check), `gda_audio` MCP tool + `audio` GitHub Action inputs, Vanilla HTML5 Canvas detection, `/lite` and `/refactor` unblocked on existing games, `gda mcp config --host windsurf`, and cross-compiled `aarch64-apple-darwin` target in `.github/workflows/release.yml`.
- **Second playable reference showcase — SOLARIS BREACH (`showcase/bevy-solaris-breach`):** 2.5D DOOM-style boomer shooter in **Bevy 0.17.3 (Rust)** with HDR Bloom, dynamic lighting, zero-halo 2D billboards, 48 kHz audio, 5/5 `MinimalPlugins` + domain tests, and zero findings across `gda doctor --full --strict`.
- **Context & workflow optimization:** Static `o200k_base` common context `1,189` tokens (`scenarios.median = 2,944.0`), `genres/<genre>/GUIDE.md` wired in `SKILL.md`, `default to chat` and optional-roles alignment across all modules, Bevy ECS in `/arch`, Track C Vector in `/art`, ADR-backed design prose, double-click `file://` beginner craft, and spoiler-free `tools/ab_benchmark.py`.
- **Expanded offline Rust CLI & Hybrid Licensing:** Native `gda init`, `gda assets --heuristics`, `gda audio`, 12 `gda slop` rules, HTML `<script src>` analysis, 13th genre (`boomer-shooter-25d`, `70` MCP resources), `docs/VERSION-SUPPORT.md`, pixel-art studio landing page (`assets/branding/hero-studio.jpg`), and **Apache-2.0** + `NOTICE` Core licensing with `showcase/LICENSE-SHOWCASE.md`.

## Next milestones (`v1.6.0+`)
- **v1.6.0 — Simplification, Craft Depth & `GDA Rescue`:** Consolidate `29 → 12–14` routes (with transition aliases), slim MCP discovery metadata (`-72%`), split the 6 Rust modules `>500` lines (`gda analyze src --strict` green in CI), rebuild `src/intent.rs`, deepen animation/camera/enemy AI/audio mix/UX craft, add rendered-screenshot checks (`gda assets --capture/--diff`) and `Mode=learn`, and run clean 2-session + `s4-ai-monolith-rescue` benchmarks across Claude Code, Codex, Antigravity, and Cursor.
- **v1.7.0+:** Cross-engine JSONL `GDA Playtest`, runtime verification in **Unity Editor** and physical mobile hardware, and refreshed Claude Directory packaging on its independent review track.
