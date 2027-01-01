# Compatibility

## Published distribution

The [v1.5.0 release](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.5.0) includes four CLI archives (Windows x64, Linux x64, Intel macOS x64, and Apple Silicon `aarch64-apple-darwin` cross-build), four host plugins, one standalone skills archive and `SHA256SUMS.txt` (prior [1.3.0 release](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.3.0) shipped three x86-64 CLI archives). See the [installation guide](installation.md) and [packaging notes](../packaging/README.md) for channels and limitations.

The [CLI](cli.md) (`v1.5.0`) supports Rust/Bevy static analysis, HTML5 Canvas detection, unified `gda doctor --full` / `--rescue` triage, state-aware prompt routing, and workspace-confined MCP with **9 tools** (`gda_next`, `gda_doctor`, `gda_read_state`, `gda_update_state`, `gda_analyze`, `gda_report`, `gda_slop`, `gda_assets`, `gda_audio`), **70 resources** (including `boomer-shooter-25d`), and **29 prompts**. The Directory channel has its own approval process. The local candidate under `plugins/gda/` prepares `1.5.1` (Apache-2.0); the published live Directory version remains `1.2.3` until Anthropic approves an update. Its presence here does not establish approval or availability.

## Release and candidate builds

The v1.5.0 binaries include bilingual intent suggestions (`gda next --intent`), PNG checks (`gda assets`) and WAV checks (`gda audio`). The release workflow consolidates platform builds into one download set. Private candidates use a separate staging directory with a prerelease version and a source fingerprint. Test editor activation separately.

## Historical evidence for 1.0.0

| Target | Evidence |
|---|---|
| Rust CLI (`1.0.0`) | `cargo test --locked`, 44/44 routing cases, 5/5 safety checks, 0/11 OSV advisories |
| Cross-version upgrade | `tools/check_upgrade.py` (`v1.0.0-rc.9` → `1.0.0`) passed on all 6 host targets |
| Python installer | Unit tests across all 6 host targets and token budget checks |
| Godot 4 | Verified with Godot `4.7.2.stable` headless boot + `doctor`, `next`, `analyze --index` |
| Unity | Verified read-only via `tools/check_projects.py` (Unity Editor runtime not executed locally) |
| Web (Phaser / KAPLAY) | Verified via CLI markers, fixtures and unit tests (Playwright E2E requires local install) |
| Claude Code plugin | `claude plugin validate` passed for all 9 skills (`gda:gda` + 8 specialists) |
| Codex / Antigravity / Cursor | Local ZIP plugin manifests packaged; native CLI validators depend on host availability |
| Mobile | Guidance only; physical device tests pending |

Claude Code, Codex, Cursor, Windsurf and Antigravity use directory adapters or local plugin packages. Automatic discovery and independent role execution depend on the host. GDA provides one skill with 29 internal routes. See [installation and invocation](installation.md) and [plugins](plugins.md).
