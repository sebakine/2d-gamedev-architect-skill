# Windows baseline for the 1.4 development cycle

Source revision `96bbd5b`, CLI 1.3.0, Windows x64. The baseline build used the locked dependency graph. All numbers describe local evidence. No release or Directory change is implied.

## Reproduction and budgets

Run `python tools/quality.py`. The original local executable was 4,066,304 bytes and the compressed CLI archive 1,391,156 bytes. Compare future archives from the same toolchain and operating system. For asset work, investigate growth over the larger of 35% or 450 KiB before approval. Measure other platforms independently.

The 200-file benchmark alternates 20 full and 20 indexed samples. Full median and p95 were 49.128 and 51.906 ms. Indexed median and p95 were 14.560 and 15.517 ms. Repeat any change over 5% on an idle machine before attributing it to code. The reference routing and defensive runs passed 44/44 and 5/5.

The common context was 1,437 tokens. The old single-module median was 1,654. Using tiktoken 0.12.0 and o200k_base with the same unchanged runtime, the six scenarios in tools/context_cost.py produced these estimates.

| Route | Tokens |
|---|---:|
| /pitch | 3282 |
| /art | 3389 |
| /arch | 3276 |
| /ui | 2558 |
| /debug | 2654 |
| /optimize | 2602 |

The new scenario median is 2,965 and nearest-rank p95 is 3,389 (maximum of six). CI limits growth to 5% common and 10% median. The estimate includes the state template, router, route map, module, engine, genre, specialist profiles and one reference. Add actual state, lessons, project files, conversation history, host instructions and tool results separately. These estimates do not predict billing.

## Distribution checks

The original 8 ZIP digests matched the GitHub release metadata. The attestation lookup returned results for all eight ZIPs but HTTP 404 for the published checksums digest. This was a presence check only. The revised workflow should collect all three candidates, compare portable contents, use Linux portable ZIP bytes, verify the final checksums and attest all nine files. After an authorized hosted run, verify each exact file with `gh attestation verify FILE --repo sebakine/2d-gamedev-architect-skill` before release. Only use the final bundle.

Run `python tools/check_skills_install.py PATH_TO_SKILLS/bin/cli.mjs --revision 96bbd5b` with skills 1.13.1. Repeat with `--slim`. The isolated local source test used the Codex copy adapter. Root installation copied 404 files (6,629,050 bytes), including 326 extras. Staging runtime-files.txt alone copied 78 files (98,257 bytes). Both retained game state across repeat install and removal. The slim staging test does not change the remote installer. Prefer the GDA installer for a small footprint. Actual editor activation, remote URL selection and cloud sync remain separate checks.

## Dependencies and showcase

Runtime dependency inventory from `cargo tree --locked`. Direct dependencies are proc-macro2 1.0.113, serde_json 1.0.157 and syn 3.0.12 (MIT OR Apache-2.0). Transitive dependencies include unicode-ident 1.0.27 ((MIT OR Apache-2.0) AND Unicode-3.0), itoa 1.0.19 and serde_core 1.0.230 (MIT OR Apache-2.0), memchr 2.8.4 (Unlicense OR MIT) and zmij 1.0.23 (MIT). Keep the packaged notices.

On an isolated import of Aether Sanctum, Godot 4.7.2 passed all five headless suites. Verbose teardown reported six leaked audio instances and two retained resources, land.wav and damage.wav. Reproduce with the command in TESTING.md plus --verbose. Check playback shutdown and deferred scene cleanup before declaring a leak during gameplay. Static validate, strict slop and strict analyze returned success. No visual or mobile test was performed.

The following 21 PNGs, 12 WAVs and 3 shaders are identified by SHA-256 relative to showcase/godot-aether-sanctum for integrity tracking. Usage terms for showcase projects are governed separately by `showcase/LICENSE-SHOWCASE.md`; file digests verify integrity only and do not grant commercial redistribution rights.

| File | SHA-256 |
|---|---|
| `assets/audio/ambient_cavern.wav` | `8b043e5b380508d1a50c975d9cf90468ac3aa010efb3d99fc9a802a3ef702bc4` |
| `assets/audio/crystal_chime.wav` | `4894dc2117ee03e90fb337b171631b0911800edebc0eea1b6d9897198b236b33` |
| `assets/audio/damage.wav` | `70d9cd98ead5740e2271ffa2270abb9707c496f5571920461c23b98bfd0398b1` |
| `assets/audio/dash.wav` | `4160bb9d6bf5caff827a200d1a2e4555083eef86c30a7702807d98c140fbd0cb` |
| `assets/audio/footstep.wav` | `64a92e6aea4bd101f3a0b56f618554d8e159a2c48a9750a6fc90a025bb9aaa93` |
| `assets/audio/hit_enemy.wav` | `1b29288682668538117a16300a738c7bb2158ff23bd3b0f078f6be225b640250` |
| `assets/audio/jump.wav` | `cb3d2afcd4faea331bc982e12e66a9917c5bb795f235d436c7425857df18992d` |
| `assets/audio/land.wav` | `481899d56cd8b7921ad54831ad91a86495a6407e9675d6ed17d3f2dc4ade3308` |
| `assets/audio/portal_open.wav` | `148cf638b124d50d5dc9a39d8d3505a1b2a1701a6772579d438efe0a68d85371` |
| `assets/audio/sentinel_charge.wav` | `9dd35edaecf22550b97ecfdf2de4bd936d52295e759318665e90202140ee75c3` |
| `assets/audio/slash.wav` | `2eb05214bfdcd21954028a83ef6a87ac6e65b6acd19a8aced36b8dc67acafca4` |
| `assets/audio/victory.wav` | `8c5f3abf37c941138534fc34a8bc780a09764eb8bc17242db8b10de207436d7e` |
| `assets/shaders/actor_fx.gdshader` | `03f1b5f0e13a5e74cd45d8585b07d6195a9221afd9a2f5ede978fec4f12cf4bb` |
| `assets/shaders/god_rays.gdshader` | `606e9d36c278104ec7196c2b32702057f3adeec152fa5a17983b6835d61f9025` |
| `assets/shaders/slash_arc.gdshader` | `d5a486c34be9f31a3752302834b5c8f4d9e62cd4bba95aa78d7ae72b0b4df19b` |
| `assets/textures/bg_far.png` | `029c72598e5db515dc03e184887b5273457dadf5ad580c9dcfedac95de873fc8` |
| `assets/textures/bg_mid.png` | `95c3b34fb4aaf19284faf9ca05b2929dc9d291df3452383f417a7a7360dfa2aa` |
| `assets/textures/bg_mid_n.png` | `ac9e952d446cfbcec01adcb847d252cd63e0fa0ffb9ea025dbc7a452bfbc9547` |
| `assets/textures/brazier.png` | `b6c10fc1caa1be7511951aad74e8b5487535bc6aa7fb222c6b8c60c45593d26d` |
| `assets/textures/brazier_n.png` | `654fe1f6a14f3ecd5f51eb4f9ac212036822c3dd463c7c1a2d36e8ce60645bdd` |
| `assets/textures/crystal.png` | `15fe5ac73f5f28d2803bcda22b7a272ce1fb24ffae7e8845f9c734b42b231d1e` |
| `assets/textures/crystal_n.png` | `0f11459224fcb0c49be9070b4a2d75b1fa4702d85fd76ac83df34d1a2f207c1b` |
| `assets/textures/hero_sheet.png` | `9204fef344417f246c41b66d973494e333a3a0dea9c6a95cba2412107f09d79f` |
| `assets/textures/hero_sheet_n.png` | `a8186f02ad2c21ad5456b4ee4137f2b95da0715f91b62f4d4becb3852218a5b5` |
| `assets/textures/light_radial.png` | `86868885ff3ffffaec3a7329fc4aa52e9b512b296720f218db2b05d69f8f4210` |
| `assets/textures/particle_soft.png` | `b8b9cebfa33fe543034a378402cbc1efe1ae1ee118a3d8eb4cded3ada8e082af` |
| `assets/textures/platform_slab.png` | `b3d40a7e3f592f7a17c2ddff1db31dfec681b44080d6a8fbeab6965f03d5263a` |
| `assets/textures/platform_slab_n.png` | `ab2f2d36ad0956ffee5423afaa74b7338dfa5b9deddb4769a0261d36346042a3` |
| `assets/textures/portal_open.png` | `82cfe7ab97e4388b22dbcf20179c53c8096639fb6c897ae2a40930370e1d21d8` |
| `assets/textures/portal_open_n.png` | `ee11bc6c6f6e362f22e0616a24d748295ed75f7c83778129a1dc1cfa68b23323` |
| `assets/textures/portal_sealed.png` | `eeba5c8bebfdac923efca8ba4cceaa558c727f2857c5cbf69869518c8b7c891d` |
| `assets/textures/sentinel_sheet.png` | `967d47f0f6a425d3a5f33a54f1eb82ce279d8f8e96dc74fdfdabe90ba462472c` |
| `assets/textures/sentinel_sheet_n.png` | `b7eaa62559a5bb7f82fa2d0e8edf638330b060eb13827a141670e06a61d4465f` |
| `assets/textures/slash_quad.png` | `1391fa34295e4eb7ae8070c7c90f8aa7a06cd1920cabed8c885ee95c4b2f2c14` |
| `assets/textures/stone_block.png` | `f594996e4fb1b2cceccb814ee51e089f9cbb67a7113bd47b48b4971039d45d0e` |
| `assets/textures/stone_block_n.png` | `7a175a2aa95fa2769c0234a19a5387e817aa81228c976564faaf2011328fa343` |
