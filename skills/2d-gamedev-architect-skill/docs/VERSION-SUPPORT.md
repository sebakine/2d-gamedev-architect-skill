# Engine versions and distribution evidence

Reviewed 2026-12-29. These are specific reference points, not a promise of support for every patch. Read only the relevant row and source when version details matter. Apply this file to the game being inspected, never to the skill's own Cargo manifest.

## Resolve before changing code

1. Identify the active game root, workspace member, target platform and build configuration. In a monorepo, ignore adjacent games, caches and vendored examples. Record the paths that establish the version.
2. Compare the requested constraint with the resolution in the lockfile and the tool actually used by the build. Include local overrides, features, renderer and platform packages. A manifest range alone is insufficient. For a CDN import record the resolved URL and version.
3. If evidence is missing, label the version unknown and give conditional advice. If sources disagree, report both and resolve the active build before recommending version-specific APIs. Preserve locks, engine versions, renderers and input settings. Obtain explicit approval for migrations. Keep a separate recovery copy and rerun baseline tests after any approved upgrade.
4. Report exact version, platform, evidence level, result and remaining uncertainty. Distinguish documentation review, static inspection, compilation and execution. Compilation cannot establish rendering, input or device performance.

## Evidence by engine

| Engine | Reference and evidence | Limit and primary sources |
|---|---|---|
| Godot | 4.7.2 stable, Windows x64. Aether Sanctum imported and passed five headless suites with zero shutdown leaks (`AudioDriverDummy` playback guarded). | No visual or device certification. [4.7.2 archive](https://godotengine.org/download/archive/4.7.2-stable/) · [4.3 TileMap migration](https://docs.godotengine.org/en/4.3/classes/class_tilemap.html) · [Velocity units](https://docs.godotengine.org/en/stable/classes/class_characterbody2d.html) |
| Unity | 6000.0.23f1 is the example editor marker. Static fixture and 6000.0 documentation review only. Check the installed Input System package separately. | No Editor or player build verified. [URP 2D Renderer](https://docs.unity3d.com/6000.0/Documentation/Manual/urp/2DRendererData-overview.html) · [Dual input handling in 1.11](https://docs.unity3d.com/Packages/com.unity.inputsystem@1.11/manual/Installation.html) |
| Phaser | 3.90.0, Chrome 159 on Windows. Two scene restarts with a single external callback per event. The fixture requests ^3.88.2 and has no pinned resolution. | Isolated lifecycle probe only. [Scene events](https://docs.phaser.io/api-documentation/3.90.0/namespace/scenes-events) · [Update timing](https://docs.phaser.io/api-documentation/3.90.0/class/scene) |
| KAPLAY | 3001.0.19, Chrome 159 on Windows. Two scene transitions with one external callback per event. | Isolated lifecycle probe only. Check the docs version selector. [Scene leave](https://kaplayjs.com/docs/api/ctx/onSceneLeave/) · [Position units](https://kaplayjs.com/docs/api/PosComp/) |
| Bevy | 0.17.3, Windows x64 (desktop Vulkan GPU). [Solaris Breach](https://github.com/sebakine/2d-gamedev-architect-skill/tree/main/showcase/bevy-solaris-breach) (2.5D DOOM-style showcase) compiled, passed 5/5 headless domain + `MinimalPlugins` ECS tests, rendered 3 GPU captures, and passed strict `analyze`/`slop`/`assets` with zero findings. | Desktop Vulkan verified; WebGPU/mobile builds unverified. [0.17 changes](https://bevy.org/news/bevy-0-17/) · [Migration guide](https://bevy.org/learn/migration-guides/0-16-to-0-17/) |

## Art and release sources

Check the target tool version and current platform policy before acting. Keep credentials, private agreements and partner dashboard data outside the report.

- For texture formats and numeric textures consult [Godot image imports](https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_images.html) and [Unity sRGB import](https://docs.unity3d.com/6000.0/Documentation/ScriptReference/TextureImporterSettings-sRGBTexture.html).
- For manifest previews, depot mapping and branches use [SteamPipe](https://partner.steamgames.com/doc/sdk/uploading). For disclosures and handheld readiness use the [Content Survey](https://partner.steamgames.com/doc/gettingstarted/contentsurvey) and [hardware review criteria](https://partner.steamgames.com/doc/steamhardware/compat).
- For channel names and build versions see [itch.io butler](https://itch.io/docs/butler/pushing.html). Store instructions are documentation-reviewed only. No upload, submission or public release was performed.
