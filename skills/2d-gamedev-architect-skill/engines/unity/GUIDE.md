# Unity 2D

## Version notes · 2026-12-29

Read ProjectSettings/ProjectVersion.txt, Packages/manifest.json and packages-lock.json. Match editor, input package, render pipeline and active quality override. The 6000.0 fixture is static. Preserve existing settings until migration is approved.

## Gotchas

- One press jumps twice → inspect Active Input Handling and callbacks. Both backends can coexist during migration. Give each action one owner, unsubscribe on disable and check one press after two re-enables.
- Lit sprites stay flat → check the camera's active URP 2D Renderer, lit material, light target sorting layers and assigned normal texture. Move one light over a known sprite before changing pipelines.
- Missed taps → queue input edges before Rigidbody2D physics, consume each once in FixedUpdate. Scale manual Update velocity by Time.deltaTime, never an absolute pose.

Keep sprite PPU consistent. Cache lookups and avoid hot-loop logging. Run EditMode rules, PlayMode restart and a device build. Compare one-second travel at two frame rates and record input, units and target in docs/ARCHITECTURE.md.
