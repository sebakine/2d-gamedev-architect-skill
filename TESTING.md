# Testing

Run from the repository root with Python 3.10+.

```sh
python -m pip install PyYAML tiktoken
python tools/quality.py
npm install --no-save --package-lock=false playwright
node tests/e2e/browser.cjs
```

The same `tools/quality.py` entry point runs on all three Quality CI runners. Use stable Rust with `rustfmt` and `clippy`. The suite builds the CLI, packages the local distribution candidate (`dist/candidate/` with `SHA256SUMS.txt` and `candidate-manifest.json`), runs Rust and Python tests (parity, state/MCP/Action contracts, analyzer/slop corpus, and isolated archive extraction smoke tests), checks ZIP contents and frozen directory metadata, exercises six install destinations in temporary game folders and writes individual logs plus `dist/quality/summary.json`. Cross-version upgrade testing requires a trusted older binary and `tools/check_upgrade.py`.

## Playable Showcase & Diagnostic Fixtures

- **`showcase/godot-aether-sanctum/`**: Full Godot `4.7.2` Forward+ Metroidvania reference slice. With Godot 4 installed, run:
  ```sh
  godot_console --headless --path showcase/godot-aether-sanctum --script res://tests/run_tests.gd
  gda validate showcase/godot-aether-sanctum
  gda analyze showcase/godot-aether-sanctum --strict
  gda slop showcase/godot-aether-sanctum --strict
  ```
- **`examples/`**: Intentionally minimal CLI diagnostic fixtures exercising Godot scene paths, Phaser TypeScript imports and Unity GUIDs. They do not demonstrate playable loops; run the CLI from each fixture root.

Browser checks require Chrome and Node (`node tests/e2e/browser.cjs`). Run [behavior evaluations](tests/evaluations/scenarios.md) separately and see [frame pacing guide](docs/performance.md) for `gda frames`.

## Focused sessions

In an exported trace for `python tools/check_session.py TRACE.json`, use `expected_file: null` and empty `allowed_writes` and `writes` arrays for a chat-only answer. Use empty objects for absent before/after state and `expected_handoff: null` when no game state exists. Otherwise preserve the saved state and phase. The checker verifies the supplied trace. It cannot observe a live host.

For a manual comparison, use the same game revision and model with fresh sessions. Ask why one hit counts twice after retry without naming the subsystem. Check for a reproduction and one adjacent risk, no generated reports, and one phase module. Then request a written audit and verify only the requested report is produced. In a playable review, withhold a screenshot and check that visual quality remains untested. Compare actual tool reads, writes, durations and fresh vs cached tokens separately from static context estimates.

## Quality evidence

Run `python tools/evaluate.py` after the release build to regenerate `dist/evaluation.json`. See [benchmarks and evaluation](docs/evaluation.md) and [measurement limits](docs/quality.md). Session replays run under `unittest` discovery.

## Intent routing and distribution checks

See the [Windows baseline, measurement limits and asset inventory](docs/baseline-96bbd5b.md). Run `cargo test --locked bilingual_corpus` for fast in-process phrase matching. Python discovery also exercises 120 CLI requests in separate processes, with 52 positive and 8 abstention cases per language. Every route is covered. These are regression examples for the phrase list, not an independent accuracy estimate or evidence of host activation.

The matrix tests use synthetic candidate archives. Hosted evidence requires a separate authorized run. The optional skills CLI probe takes a local CLI path and uses a temporary game. By default it reads a committed revision. Use `--working-runtime` to stage only the files listed in runtime-files.txt, or `--standalone PATH` for a trusted ZIP. Choose an adapter with `--agent claude-code`, `--agent codex`, `--agent antigravity` or `--agent cursor`. Run these probes separately from editor discovery tests.

## Engine guidance

The [version matrix](skills/2d-gamedev-architect-skill/docs/VERSION-SUPPORT.md) separates runtime probes from documentation and static fixtures. To reproduce the isolated browser checks with Playwright and Chrome already available, run the following from the repository root.

```sh
npm install --prefix dist/f2-web --ignore-scripts --no-audit --no-fund phaser@3.90.0 kaplay@3001.0.19
node tests/e2e/engine-guides.cjs
```

Each engine enters a scene three times. The probe requires two cleanups, three total responses to three events and zero page errors. It loads local bundles and blocks browser network requests. It does not exercise a complete game, device audio, rendering quality or store submission.

The shipping estimates in dist/evaluation.json model Godot, metroidvania and the producer role, with the release template for /release. Add optional_version_matrix only when the entire matrix is read. These estimates stay outside the fixed six-scenario comparison.

## PNG audit regression checks

After the quality build, run `python -m unittest discover -s tests -p test_assets.py -v`. The temporary fixtures use the Python standard library to construct 33 valid pixel cases (including Adam7, palette keys and 16-bit alpha) plus malformed, unsupported, alignment and budget cases. The audit itself runs entirely in Rust. The archive test checks for PNG license notices and duplicate entries.

Run `gda assets showcase/godot-aether-sanctum --strict --json` for the reference slice. Compare the count and base RGBA8 estimate with `gda analyze showcase/godot-aether-sanctum --json` only when all files decode. On the 96bbd5b showcase, expect 21 images, 16,222,208 base bytes and an informational finding for slash_quad.png. The opaque channel may be intentional. Confirm actual blending in the engine before changing it.

Compare local release ZIP sizes against a build from the same OS and toolchain. The addition of png 0.18.1 pulls in two versions of miniz_oxide in this lockfile. Repeated crate names use version-qualified license directories. Recheck the dependency tree and advisories after lockfile changes.

## Private release rehearsal

For a future candidate, for example, run `python tools/private_rc.py 1.6.0-rc.1 --previous PATH_TO_TRUSTED_GDA` in the checkout. Use a locally trusted prior executable for upgrade tests. The script builds from a temporary snapshot of tracked and non-ignored untracked files, leaves the checkout version alone and never publishes. Check the input inventory before running it. It requires a fresh output directory under dist and the same dependencies as the local quality suite. Use Python 3.11+ for the separate OSV check.

Review the generated source hashes, checksums and local evidence. The host-specific CLI, four generic host plugins and standalone ZIP are for private review. The generic Claude ZIP is independent from the frozen Directory submission. Do not use the local checksums as the final matrix manifest. Browser, editor, engine, other OS and hosted provenance checks have separate evidence.
