# GDA CLI

Install from the repository with `cargo install --path . --locked`. Alternatively run `cargo run --locked -- doctor ../game`. The standalone executable runs locally without Python, an engine or an internet connection. Building from source needs Cargo and its dependencies.

| Command | What it checks |
|---|---|
| `gda init --engine <godot\|unity\|web\|bevy> [--root DIR] [--layered] [--json]` | Non-destructively scaffold minimal `docs/`, feature root, and test folders without Python (pass `--layered` for full `Domain`/`Application`/`Adapters` + `data/` templates) |
| `gda doctor ../game [--full \| --rescue] [--strict] [--json]` | Identify root markers & state, run unified `analyze + slop + assets + audio` triage (`--full`), or add blast-radius extraction order (`--rescue`) |
| `gda validate ../game [--json]` | Require state and flag conflicts for CI |
| `gda next ../game /prototype` | Recommend a phase using state and prerequisites. [Routing guide](plugins.md) |
| `gda next [ROOT] --intent "Mi personaje atraviesa las paredes"` | Suggest a phase using English or Spanish phrases (diacritic-insensitive; also supported via MCP `gda_next.intent`). Uses the same prerequisites as explicit routes. |
| `gda state init\|get\|set ...` | Atomically initialize, read or update `docs/STATE.md` respecting `Locked` keys |
| `gda analyze ../game [--index] [--strict]` | Static dependency/cycle/God Object/asset scan with explicit coverage (`gd`, `cs`, `js`/`ts`/`mjs`/`tsx`, `rs`; configurable via `.gdarc.json`) |
| `gda assets ../game [--heuristics] [--json\|--sarif] [--strict]` | Decode static PNGs and check explicit project budgets, import rules, and optional fake-transparency/alpha-halo heuristics. |
| `gda audio ../game [--json\|--sarif] [--strict]` | Audit WAV headers, size budgets, digital clipping, silence, and sample rates offline (JSON or SARIF 2.1.0). |
| `gda slop ../game [--json] [--strict \| --fail-on error\|warning]` | Detect 12 GameDev AI-slop anti-patterns across Godot, Unity, Phaser/KAPLAY/HTML5 Canvas, and Bevy (legacy APIs, hot-loop loads/lookups/listeners/logs/allocations, mixed input, FPS-dependent motion, Bevy unwraps, opt-in pixel filter) |
| `gda graph ../game [--mermaid\|--dot\|--json]` | Export the local script dependency graph as Mermaid, Graphviz DOT or JSON |
| `gda watch ../game [--interval MS] [--once]` | Continuously watch and re-analyze using `.gda-index.json` when scripts change |
| `gda report a.json b.json [--json\|--sarif]` | Consolidate review evidence to Markdown, JSON or SARIF 2.1.0 |
| `gda frames frames.csv 60 [--json] [--column NAME]` | Check the [frame pacing budget](performance.md) (supports multi-column CSV) |
| `gda mcp [--workspace DIR \| --allow-any-root] [--read-only]` | Start a local JSON-RPC 2.0 MCP server over stdio (confined to workspace root by default; pass `--read-only` to disable state/index writes) exposing 9 tools (`gda_assets` and `gda_audio` included), 70 resources (13 genres + 8 bundled templates) and 29 phase prompts |
| `gda mcp config --host NAME` | Print ready-to-paste MCP server config for `claude`, `cursor`, `antigravity`, `windsurf`, `gemini`, `codex` or `generic` |
| `gda completions <bash\|zsh\|powershell>` | Generate shell completion scripts |
| `gda routes` | Print embedded routes and module paths |

Omit the directory to inspect the current working directory. Point at one game at a time. GDA reads project.godot, ProjectSettings/ProjectVersion.txt, direct Phaser or KAPLAY dependencies in package.json, Bevy dependencies in Cargo.toml and docs/STATE.md. It does not execute project code or install packages. A missing marker is a warning. CDN-only games and nested workspaces may need manual identification. Multiple supported markers require review.

The state check enforces the template keys, known phase and engine, valid lock references, unique fields and the 30-line limit. If a conflict appears, confirm the root and reconcile decisions with the project owner before editing. Never infer a successful launch from a passing metadata check.

Exit 0 means no blocking findings, 1 means a failed check, 2 means an invocation or input error. In JSON mode, successful inspections and findings return ok, markers, phase, warnings and errors. Exit 2 writes diagnostics to stderr. Check the exit code before parsing output.

## State and MCP (v1.3.0+)

Existing state files from `1.2.0` need no migration. Run commands in the game directory. With `Locked=Engine,Genre`, the following examples require owner approval.

| Intent | CLI | MCP arguments for `gda_update_state` |
|---|---|---|
| Change the engine once, keep both locks | `gda state set Engine=web --unlock Engine` | `{"updates":{"Engine":"web"},"unlock":["Engine"]}` |
| Remove only the engine lock | `gda state set Locked=Genre --unlock Engine` | `{"updates":{"Locked":"Genre"},"unlock":["Engine"]}` |
| Remove both locks | `gda state set Locked=none --unlock Engine --unlock Genre` | `{"updates":{"Locked":"none"},"unlock":["Engine","Genre"]}` |

Each row starts from the same original state. Every removed lock needs its own authorization. An unlock applies only to that call. Adding protection requires no unlock unless `Locked` itself is protected. Duplicate assignments, unknown unlocks and invalid fields reject the whole update. GDA checks explicit key names. The client remains responsible for obtaining consent.

GDA stages writes beside the state file and rechecks the original before replacing it. Initialization uses exclusive file creation (`create_new`) so it works across FAT32/exFAT/FUSE filesystems without overwriting an existing state. If interrupted, stop all writers, compare `docs/.STATE.md.pending` with `docs/STATE.md` and preserve both before moving the pending file aside. Read the current state again before retrying. External editors do not participate in this write protocol.

`prompts/get` accepts both `prototype` and `/prototype`. It uses the same state snapshot and prerequisites as `gda next` and `gda_next`. With no confirmed loop it returns the pitch module. Missing scope or contracts selects plan or architecture respectively. Conflicting engine evidence selects doctor. The response keeps one user text message and reports the selected route and reason. Invalid state produces a request error. Use `resources/read` with `gda://module/prototype` to inspect the original instructions without routing.

Discover the eight bundled Markdown templates (including `LESSONS_TEMPLATE.md`) via `resources/list`. Read them by exact filename, for example `gda://template/LESSONS_TEMPLATE.md` or `gda://template/RELEASE_TEMPLATE.md`. Existing module, engine, genre and agent URIs still work. Clients can distinguish builds using resource discovery even before a version bump.

## Install and maintain the bundled skill

Extract the archive for your OS. Run ./gda on Unix or .\\gda.exe in PowerShell from the extracted folder, or put the executable on PATH. On Unix restore the execute bit with `chmod +x gda` if needed. The executable contains the runtime and works offline.

```sh
gda hosts --root ../game
gda install --host cursor --root ../game --dry-run
gda install --host cursor --root ../game
gda update --host cursor --root ../game
gda uninstall --host cursor --root ../game
```

Choose claude, cursor, codex, antigravity, windsurf or generic. Hosts reports CLI names found on PATH and project folders, not account status or GUI availability. Codex and Antigravity share a directory. Removing it affects both. Root defaults to the current directory.

Install refuses conflicting files. Update installs the version embedded in the executable, including older versions if you choose an older binary. Download the desired CLI first. Update and uninstall move the complete old installation, including any custom files, under .gda-backups in the game root. Keep backups private and out of version control. Restore by moving a saved directory back to the original vacant skill path. Neither operation removes the CLI itself.

## Inspect project structure

`gda analyze ../game --json` counts script and scene assets, lists direct npm and Unity package names, flags scripts over `max_lines` (default 500), checks Godot text scene resource paths and signal handlers, validates Unity `.meta` / GUID links and reports a `coverage` object (`status`: `scanned`, `partial` or `no_scripts_analyzed`, `by_extension`, `oversized`, `unparsed`). Findings return exit 0 unless `--strict` is passed. Check UID fallback before concluding a Godot resource is missing. The CLI uses static lexical/AST checks and never runs the game, build scripts or Rust macros. Hidden folders, common build directories and symlinks are skipped. Text files over 4 MB are counted as oversized and skipped for content analysis. Binary `.scn` files are counted only.

## Architecture review

```sh
gda analyze ../game --markdown > review.md
gda analyze ../game --index --json
gda slop ../game --fail-on error --json
```

- **Dependencies and cycles:** JS/TS relative imports, multiline `import`/`export ... from`, `require()`/`import()` and `tsconfig.json` `paths` aliases; Godot `res://` `load`/`preload` and `.tscn` references resolved against the nearest ancestor `project.godot` (supporting nested Godot roots); C# `namespace`/`using` links (nested Unity `Assets/` subfolders require pointing at the Unity game root); and Rust `.rs` static syntax parsed via `syn` (separating structural `mod` declarations in `rust_mod` from `use crate::`/`self::`/`super::` imports in `rust_use`, checking cycles only on `use` edges to avoid artificial module-tree cycles). Dynamic paths, `#[path]` attributes, macro-generated items and inline `#[cfg(test)]` modules are outside static coverage.
- **God Object heuristic:** Flags a declared type (`class`/`struct`/`interface`, or top-level script) matching at least `god_object_threshold` (default 3) of four marker families (`input`, `physics`, `audio`, `ui`) after stripping comments and string literals. Separate classes in one file are counted independently, and generated files (`.g.cs`, `.generated.cs`, `.d.ts` or `// <auto-generated` header) are excluded. Nested helper structs inside a class or dynamic dispatch can still cause misses or noise; always review responsibilities manually before refactoring.
- **AI-slop rules and `.gdarc.json`:** `gda slop` strips comments/strings for GDScript, C# and JS/TS and inspects Rust ASTs for `bevy`/`bevy_ecs` `Query` systems (skipping `#[cfg(test)]` modules and `#[test]` functions). `godot-pixel-filter` is opt-in via `"pixel_art": true` in `.gdarc.json` rather than inferred from `PPU`. Override any rule severity (`off`, `warning`, `error`) in `slop_rules` (see [schemas/gdarc.schema.json](../schemas/gdarc.schema.json)) and gate CI with `--fail-on error`, `--fail-on warning` or `--strict`.
- **Assets and promises:** PNG base memory uses width × height × 4 from the header (default threshold `max_texture_mib`: 16 MiB); uncompressed WAV files are flagged at `max_audio_mib` (default 10 MiB). Add `GDA-Requires: src/player.ts` under `docs/*.md` to verify exact project-relative file presence.
- **Incremental index:** Only `--index` writes `.gda-index.json` (`schema: "gda-v2"`) in the game root. Keep it out of version control. It caches script facts by size and modification time and rebuilds automatically if the schema changes. Assets, documents and graph relationships are checked each run.

## Consolidate review findings

```sh
gda report gameplay.json qa.json > review.md
gda report gameplay.json qa.json --json
gda report gameplay.json qa.json --sarif > review.sarif
```

Pass one file per reviewer for a single revision. See the [evidence format](../skills/2d-gamedev-architect-skill/templates/REVIEW_PROTOCOL.md). The Rust CLI reads existing evidence locally. It does not launch agents or verify their claims. Keep input files separate from the output. Capture stdout even on exit 1. `--json` and Markdown retain all findings including `verified` history for auditability; `--sarif` emits only unresolved (`open` and `unverified`) findings so verified history does not trigger stale Code Scanning alerts.

| Exit | Meaning |
|---|---|
| 0 | No unresolved critical or high findings in supplied reports |
| 1 | At least one critical or high finding is open or unverified |
| 2 | Invalid input, duplicate reviewer or finding ID, or mixed revisions |

Review coverage manually. A self-review or a partial report can still exit 0. Never publish solely on that basis.

## Local intent suggestions

The optional `--intent` flag (and the optional `intent` argument of MCP `gda_next`) matches a small bilingual phrase list with Spanish diacritic folding (for example `"¿Dónde quedamos?"` and `"donde quedamos"` both map to `/resume`). Give it a single task in quotes, up to 4096 UTF-8 bytes (`ROOT` defaults to `.` when omitted). It returns the inferred request and the phase allowed by project state. In builds from `main`, “What can I finish this weekend?” and “Planifica el prototipo” suggest `/plan`. A build request such as “Build the prototype from the approved Game Brief” still needs a recorded loop, slice and confirmed contracts. Missing decisions lead to `/pitch`, `/plan` or `/arch` respectively. The CLI cannot see approval in chat. Unknown, ambiguous or explicitly negated phrases return exit 2 (or an MCP error). Choose an explicit route in that case. Matching cannot interpret every negation or infer consent. The command only suggests a phase and never executes a request.

When a single game is detected without saved state, `/resume` recovers context from the project in chat. `/juice`, `/ui` and `/level` start with inspection. Existing state gates and engine conflicts still take precedence. A plain `gda next` on an untracked game still suggests `/doctor`.

An explicit read-only phrase at either end, such as “without edits” or “sin cambiar archivos”, adds `"read_only": true` to the CLI and MCP routing result. Keep this restriction when passing the original goal to the assistant. This flag is advisory. Its absence never grants write access. A HUD can be the subject of a visual review or small patch. For separate actions choose one phase first.

For a pitch, try `gda next . --intent "Game brief for a puzzle without writing code"`. The optional `genre_guide` field points to one bundled guide. Saved Genre takes priority. An unfamiliar or mixed genre can leave the field absent. The assistant can read the opening section via `gda://genre/puzzle` or the skill folder. This hint never sets a genre, starts a build or writes a brief.

## PNG audit

Run from the game root. Check `gda --help` for availability. The local Rust command reads one PNG at a time. It never edits assets or writes an index.

```sh
gda assets .
gda assets . --json
gda assets . --strict --sarif
```

For example, merge these optional properties into the project's `.gdarc.json` if the sprite pipeline requires transparency and the atlas compressor requires four-pixel blocks.

```json
{
  "max_texture_mib": 16,
  "ignore_dirs": ["vendor"],
  "assets": {
    "max_decode_bytes": 67108864,
    "max_total_mib": 128,
    "profiles": {
      "sprites": {"require_transparency": true, "detect_fake_transparency": true, "detect_alpha_halo": true},
      "sprites/backgrounds": {},
      "pixel": {"max_colors": 32},
      "atlases": {"multiple_of": 4},
      "legacy": {"power_of_two": true}
    }
  }
}
```

Profiles use exact, case-sensitive directory names relative to the root, separated by forward slashes. Use `.` for the root default. The closest ancestor replaces its parent entirely. No power-of-two, alignment or transparency requirement applies by default. Each pixel counts once, including Adam7 passes. JSON distinguishes a physical alpha channel, tRNS metadata, fully transparent pixels and partial coverage. A used transparent palette entry counts even without a dedicated alpha channel.

| GDA-ASSET rule | Level | Meaning |
|---|---|---|
| 001 | Error | Unreadable or invalid PNG |
| 002 / 010 | Error | Individual / accumulated base RGBA8 estimate exceeds an explicitly set budget |
| 003 | Error | All pixels opaque despite required transparency |
| 004 / 009 | Info | Opaque alpha channel / fully transparent image |
| 005 | Warning | Opt-in (`detect_fake_transparency`): painted neutral checkerboard or uncut white/chroma backdrop on opaque image |
| 006 | Warning | Opt-in (`detect_alpha_halo`): white matte fringe or magenta/green chroma spill along semi-transparent silhouette edge |
| 007 | Warning | Dimensions violate the selected profile |
| 008 | Warning | Opt-in (`max_colors`): distinct visible RGB colors exceed profile pixel-art palette cap |
| 011 / 012 | Error | Decoder limit reached / animated PNG unsupported |

Exit 0 passes the selected policy. Exit 1 means errors or, with `--strict`, warnings. Information never blocks. Exit 2 indicates usage, traversal or configuration failure. JSON includes a per-image list and counts. SARIF 2.1.0 maps information to notes. Check decoded versus discovered files and skipped links. Zero PNGs means no coverage.

Only successfully decoded images contribute width × height × 4 bytes each, excluding mipmaps and compression. Equal budgets pass. The existing `analyze` command retains its header-only threshold (16 MiB by default, inclusive). Neither measures actual GPU allocations.

The decoded size check limits both base RGBA8 and expanded output to 64 MiB by default (configurable from 1 byte to 256 MiB). The encoded file cap is 256 MiB and each axis is limited to 65,536 pixels. A separate 16 MiB decoder allocation budget applies. These are per-image safeguards, not a process memory guarantee. Dot entries, build/cache directories shared with analyze, configured ignore_dirs, symlinks and redirected Windows junctions/mount points are skipped (while ordinary local OneDrive cloud entries at their canonical path remain eligible). The walk stops with an error beyond depth 32 or 20,000 non-excluded entries. Other image formats are outside this audit; heuristics (`005`, `006`, `008`) are opt-in per profile directory and never block by default.

## WAV audio audit

Run `gda audio . [--json|--sarif] [--strict]` from a game root to validate uncompressed `.wav` assets offline with zero external dependencies (PCM 8/16/24/32-bit and IEEE float 32/64-bit, up to 64 MiB per file):

| GDA-AUDIO rule | Level | Meaning |
|---|---|---|
| 001 / 007 | Error | Corrupt/truncated/unsupported WAV header or file exceeds 64 MiB safety limit |
| 002 | Error | File exceeds configured `max_audio_mib` in `.gdarc.json` (default 10 MiB) |
| 003 | Warning | Sustained digital clipping (`>= 4` consecutive samples at full scale `>= 0.999`) |
| 004 | Warning | Entirely silent WAV (`peak < -80 dBFS`) |
| 005 | Info | Non-standard game sample rate (not `44100` or `48000` Hz) |
| 006 | Info | Long uncompressed WAV (`>= 2 MiB` and `>= 10s`) candidate for Ogg/Opus compression |
