<div align="center">

<img src="assets/atlas/companions.webp" width="142" alt="Brasa + Lumen">
<h1>2D GameDev Architect (GDA)</h1>
<strong>From an idea to a playable level with your AI coding agent</strong>

[English](README.md) · [Español](README.es.md) · [What GDA Does](#workflow) · [Install](#install) · [Showcases](#showcase) · [Benchmarks](docs/evaluation.md) · [29 Routes](docs/commands.md) · [Engine and AI guides](https://sebakine.github.io/2d-gamedev-architect-skill/#guides) · [Web](https://sebakine.github.io/2d-gamedev-architect-skill/)

[![Quality](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/ci.yml) [![macOS](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/macos.yml) [![Security Audit](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml/badge.svg)](https://github.com/sebakine/2d-gamedev-architect-skill/actions/workflows/security.yml) [![Claude Directory](https://img.shields.io/badge/Claude_Directory-Official-d97757)](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-51d9be)](LICENSE) [![v1.5.0](https://img.shields.io/badge/release-v1.5.0-7568df)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/gda-skills-standalone.zip)

<a href="https://ko-fi.com/sebakinedev"><img src="assets/branding/kofi.svg" width="185" height="28" alt="Support GDA on Ko-fi"></a>

</div>

![Brasa and Lumen watching the stars from their workshop above the harbor](assets/atlas/roof.webp)

**2D GameDev Architect (GDA)** is an open-source AI skill by [sebakine](https://github.com/sebakine) for building 2D and 2.5D games in **Godot 4, Unity, Phaser, KAPLAY and Bevy (Rust)**. Start with a [first playable prototype](docs/getting-started.md) in Claude Code, Codex, Antigravity, Cursor or Windsurf. Already have a game? Use the [offline Rust CLI](docs/cli.md) to diagnose code dependencies, sprite transparency and clipped audio.

```bash
npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill
```

**First game?** Try “Help me build a one-room game where a light reveals a hidden exit. Give me a default control, a win condition and a way to restart. Ask only what changes the game.” [Try the first-play checklist](https://sebakine.github.io/2d-gamedev-architect-skill/first-play/) · [Compare GDA with an unaided agent](https://sebakine.github.io/2d-gamedev-architect-skill/benchmarks/)

## Three worlds to design

These AI illustrations with custom game interfaces are design studies. The engines below are suggested targets. [See actual game captures](#showcase).

| [Bellfall](assets/atlas/spire.webp) · Godot 4 | [Alpine Relay](assets/atlas/alpine.webp) · Unity | [Below the Tide](assets/atlas/abyss.webp) · Phaser |
|---|---|---|
| ![A sword strike deals 48 damage to a clockwork moth](assets/atlas/spire2.webp) | ![Second place at 108 km/h in the Alps](assets/atlas/alpine2.webp) | ![Sonar at 124.6 metres with 80% oxygen](assets/atlas/abyss2.webp) |
| Make each hit readable. | Show the rival and the next turn. | Keep oxygen and depth in view. |

Select a title for the widescreen composition. Select an image for the phone layout.

### Try a design decision in your game

> Use GDA. I have four hours to prototype a dive. Let me find a ruin with sonar before my oxygen runs out. Plan the smallest version I can play. No code yet.

On `main`, start with a short **Game Brief** in chat. Ask for a **playable milestone** with a time budget and explicit cuts. Once you approve the build, try the boundary case. Does opening the map pause oxygen use? Ask for a **Playtest** to check the result and a **Visual Review** to see whether the warning stays readable on a phone.

<a id="workflow"></a>
## How GDA works

GDA selects one of [29 routes](docs/commands.md) for the task at hand. Describe the problem in your own words. The [12 specialist roles](skills/2d-gamedev-architect-skill/agents) provide design, art, audio, engineering and testing guidance when needed.

| When this happens | Try asking |
|---|---|
| You have an idea and one weekend | “Pick one mechanic and tell me what to cut so I can finish on Saturday.” |
| Jumping feels heavy | “Keep the jump height. Change only the descent and show me how to compare both versions.” |
| Players lose sight of enemies | “Review this screenshot at phone size. What competes with the enemy for attention?” |
| Damage doubles after restarting | “Reproduce it twice, trace the event listener and propose a reversible change.” |

The [Rust CLI](docs/cli.md) checks dependencies, sprites, audio and frame times offline. Project memory is optional. If the game cannot run, gameplay remains untested. To learn whether players understand or enjoy a mechanic, watch someone play. [See evaluations and limits](docs/evaluation.md).

<a id="install"></a>

[Build your first game with Gemini CLI](https://sebakine.github.io/2d-gamedev-architect-skill/gemini-cli/) · [Fix a missed jump in Godot](https://sebakine.github.io/2d-gamedev-architect-skill/godot/) · [Test a Bevy game rule](https://sebakine.github.io/2d-gamedev-architect-skill/bevy/)

## Install

Choose **one** method per project, then open a fresh AI coding session in your game root:

| Method | Best for | Setup |
|---|---|---|
| **`skills.sh` CLI** | Fastest cross-agent terminal install *(copies one self-contained folder; keep `--skill`, the repository also holds the Claude plugin copy)* | `npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill` |
| **[Compact ZIP](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip)** | Main skill from `main` with bundled roles, without repository extras | [Install with the CLI](docs/installation.md#compact-zip) · [SHA-256](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip.sha256) |
| **[Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory)** | Claude Code, Cowork &amp; Claude apps | One-click official plugin listing (independent review cadence) |
| **[Standalone ZIP (v1.5.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/gda-skills-standalone.zip)** | Zero dependencies (no Rust, Python, or Node) | Extract all 13 folders (`gda` + 12 `gda-*`) directly into your agent's skills folder below |
| **[Rust CLI (v1.5.0)](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.5.0)** | Local static audits, MCP &amp; repeatable updates | `gda install --host cursor --root .` |
| **[GitHub Action (v1.5.0)](https://github.com/marketplace/actions/gda-2d-gamedev-architect-check)** | Run architecture, PNG and WAV checks in CI. [Workflow example](docs/action.md) | `uses: sebakine/2d-gamedev-architect-skill@v1.5.0` |

**For a lightweight install**, extract the compact ZIP into the skills folder below. Check for `2d-gamedev-architect-skill/SKILL.md`. It excludes gallery images and separately licensed showcase projects. The GitHub command can copy both. Use one installation method per project.

| AI Coding Agent | Skills folder for Standalone ZIP | Expected router file | First request |
|---|---|---|---|
| Claude Code | `.claude/skills/` | `.claude/skills/gda/SKILL.md` | `/gda /pitch` |
| Codex | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `$gda /doctor` |
| Antigravity | `.agents/skills/` | `.agents/skills/gda/SKILL.md` | `Use GDA /plan` |
| Cursor | `.cursor/skills/` | `.cursor/skills/gda/SKILL.md` | `Use GDA /debug` |
| Windsurf | `.windsurf/skills/` | `.windsurf/skills/gda/SKILL.md` | `Use GDA /resume` |
| Gemini CLI | `.gemini/skills/` | `.gemini/skills/gda/SKILL.md` | `Use GDA /pitch` |

Codex and Antigravity share `.agents/skills/` (and `skills.sh` also places Cursor under `.agents/skills/`). Slash routes like `/pitch` are internal routing cues; you can also just write in plain English or Spanish. See [full installation](docs/installation.md), [plugin archives](docs/plugins.md), [token economy](docs/token-economy.md), and [first session](docs/getting-started.md).

## Pick a starting point

Use these prompts with the skill from this repository. The offline CLI suggests a route. Your assistant runs the actual session with the tools it has.

| Goal | Try this |
|---|---|
| **First Game** · `/pitch` | “I want a first game about catching stars. Suggest one screen and one button. Wait for my approval, then make it playable offline and show me how to retry.” |
| **Playtest** · `/playtest` | “Test my game from a clean start. Win, lose and restart twice. Tell me what failed and what you couldn't test. Leave the code alone.” |
| **Game Doctor** · `/doctor` | “Review my game without editing. Identify the engine, trace how a run resets and tell me which risk to investigate first.” |
| **Visual Review** · `/review` | “Review my screenshots at phone size. Which cue is hardest to see, where and why? Suggest one fix.” |
| **Game Feel** · `/juice` | “The jump feels floaty. Compare the same jump before and after one change. Preserve peak height.” |
| **Safe Iteration** · `/lite` | “Make one reversible change to increase text size. Check that the longest label fits. Tell me exactly how to undo it.” |

## Try your first review

Paste this into your AI coding agent on any existing game:

> Use GDA /doctor on this game in read-only mode. Identify the engine and version evidence. Trace what happens when I restart twice. Give me one likely risk, the file to inspect and a way to reproduce it. Mark anything you could not verify.

For example, two points per pickup after a restart often means an event listener survived the previous scene. Ask for a test that counts one callback per pickup before and after two restarts.

<details><summary><b>Starting a new game from scratch? Copy this /pitch prompt</b></summary>

> Use GDA /pitch. I have six hours to make a Godot platformer where a lantern reveals hidden platforms. Compare two ways to teach the mechanic, recommend an engine/visual track with evidence, define success and failure, and wait for my approval before writing code.

</details>

### From an idea to a Game Brief

> Use GDA /pitch. I want a calm fishing game for my phone. Pick the details for me. Show me the first ten seconds and one way to test the idea. No code yet.

If a choice matters, GDA asks one question at a time. If you delegate, you get a short proposal in chat. For example, tap when the float dips. An early tap catches nothing. Ripples make the bite visible with audio off. Try one pond before adding a shop. Approve the build separately.

[Explore the 13 genre guides](skills/2d-gamedev-architect-skill/genres/) · [Set the creative direction](skills/2d-gamedev-architect-skill/modules/03-art-audio-spec.md)

### From the brief to a playable build

> Use GDA /plan. I have four hours and a working pond scene. Plan one playable fishing round with the sound off. What would you cut? No code yet.

Keep one pond and defer the shop. Allow three hours for the interaction and one for integration and checks. Once you approve the scope and confirm who owns the catch count, try this in a new session.

> Use GDA /prototype. Build the approved round. Show me how to play. Check an early tap, a double tap during a bite and two retries. Tell me what you actually tested.

## What can you ask?

| In plain words | Route | What you get |
|---|---|---|
| I have a game idea, where do I start? | [`/pitch`](skills/2d-gamedev-architect-skill/modules/01-discovery-gdd.md) | One meaningful choice or a brief with adjustable defaults |
| What can I finish this weekend? | [`/plan`](skills/2d-gamedev-architect-skill/modules/02-agile-roadmap.md) | One playable milestone with explicit cuts and acceptance tests |
| Where did we leave off? | [`/resume`](skills/2d-gamedev-architect-skill/modules/11-resume.md) | Saved decisions or a read-only check of the existing game, followed by one next step |
| My character clips through walls | [`/debug`](skills/2d-gamedev-architect-skill/modules/18-debug.md) | Root-cause repro, collision check, minimal fix and regression test |
| My sprites look flat or have white fringes | [`/art`](skills/2d-gamedev-architect-skill/modules/03-art-audio-spec.md) | Visual translator to real fixes: alpha/halos, filtering and lighting |
| Hits feel weak | [`/juice`](skills/2d-gamedev-architect-skill/modules/05-game-feel-juice.md) | Hitstop, anticipation, camera, layered audio and impact readability |
| The game stutters on mobile | [`/optimize`](skills/2d-gamedev-architect-skill/modules/17-optimize.md) | Device test, draw calls/memory audit and `p95`/`p99` frame budget |
| Can we ship this build to Steam / itch.io? | [`/release`](skills/2d-gamedev-architect-skill/modules/23-release.md) | Blockers, SteamPipe/butler checklists, evidence and rollback plan |

Browse all [29 routes](docs/commands.md), [5 engine guides](skills/2d-gamedev-architect-skill/engines), and [13 genre guides](skills/2d-gamedev-architect-skill/genres).

<a id="showcase"></a>
## Reference Showcases (2D Godot 4 + 2.5D Bevy Rust)

### 1. Aether Sanctum · 2D Action-Platformer (Godot 4.7.2)

![Aether Sanctum in Godot 4. A knight jumps between torchlit platforms in a ruined sanctuary.](assets/showcase/aether-sanctum.png)

<p><img src="assets/showcase/entrance.png" width="49%" alt="First chamber and crystal"> <img src="assets/showcase/portal.png" width="49%" alt="Sentinel guarding the portal"></p>

Open [project.godot](showcase/godot-aether-sanctum/project.godot) in Godot 4.7.2 to inspect a full 2D vertical slice (lit parallax, tangent-space normal maps, combat feedback, 48 kHz audio rig, and clean domain/adapter boundaries). All [five headless suites](showcase/godot-aether-sanctum/tests/run_tests.gd) pass cleanly with zero shutdown leaks, and strict `gda` checks report zero findings.

### 2. Solaris Breach · 2.5D DOOM-Style Shooter (Bevy 0.17 · Rust)

<p><img src="assets/showcase/solaris-breach.png" width="49%" alt="Solaris Breach 2.5D corridor combat against Demon Sentinel with Solar Pulse Cannon"> <img src="assets/showcase/solaris-portal.png" width="49%" alt="Solaris Breach unlocked Extraction Portal"></p>

Run `cargo run --locked` inside [showcase/bevy-solaris-breach](showcase/bevy-solaris-breach/README.md) to play a first-person 2.5D corridor shooter written in Rust with HDR Bloom, dynamic lighting, zero-halo 2D billboard sprites, and 48 kHz audio. It passes 5 deterministic domain &amp; Bevy `MinimalPlugins` tests (`cargo test --locked`), `cargo clippy -- -D warnings`, and every strict `gda` gate (`validate`, `analyze`, `slop`, `assets`, `audio`) with zero findings.

## Local Rust CLI &amp; MCP Server

The optional [Rust CLI](docs/cli.md) runs offline with zero external runtime dependencies (`#![forbid(unsafe_code)]`, `0` shell spawns). Its workspace-confined local MCP server exposes **9 tools, 70 resources, and 29 prompts** (`v1.5.0`, covering Windows x64, Linux x64, macOS Intel, and macOS Apple Silicon).

```sh
gda doctor . --full           # Unified engine, state, arch, slop, PNG & WAV check (add --rescue for safe surgery order)
gda analyze . --strict        # Dependency cycles, God Objects, HTML/scene refs & signals
gda slop . --strict           # 12 engine anti-patterns (Godot, Unity, Web/Canvas, Bevy)
gda assets . --heuristics     # PNG integrity, RGBA8 budgets, fake transparency & alpha halos
gda audio . --strict          # WAV headers, clipping, silence & sample rates
gda graph . --mermaid         # Export script dependency graph (Mermaid, DOT, or JSON)
```

Also included in `v1.5.0` (or via `cargo install --path . --locked`): `gda init --engine <godot|unity|web|bevy> [--layered]` scaffolds a minimal game workspace without Python; `gda mcp` confines paths to the workspace by default (`--workspace` / `--allow-any-root`, plus `gda mcp config --host windsurf`); and `gda next --intent "my game crashes"` maps English or Spanish phrases to the state-gated route.

[Engine evidence](skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md) · [Benchmarks](docs/evaluation.md) · [GitHub Actions](docs/action.md) · [Frame pacing](docs/performance.md) · [CLI &amp; MCP](docs/cli.md) · [Troubleshooting](docs/troubleshooting.md) · [FAQ](docs/faq.md) · [Compatibility](docs/compatibility.md) · [Roadmap](ROADMAP.md)

## Contributing &amp; Security

[Open an issue](https://github.com/sebakine/2d-gamedev-architect-skill/issues/new/choose) with engine version and reproduction steps, report vulnerabilities privately via [SECURITY.md](SECURITY.md), or [submit a pull request](CONTRIBUTING.md) with a focused change and a [test](TESTING.md).

[Apache-2.0 (Core)](LICENSE) · [Showcase License](showcase/LICENSE-SHOWCASE.md) · [NOTICE](NOTICE) · [sebakine](https://github.com/sebakine)
