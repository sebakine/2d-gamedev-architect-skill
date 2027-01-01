# Godot 4

## Version notes · 2026-12-29

Match project.godot features to the editor and export templates. config_version alone cannot identify the editor patch. Keep older maps intact. For new 4.3+ work prefer TileMapLayer over deprecated TileMap. Ask before conversion.

## Gotchas

- Slow player → check for double time scaling. In _physics_process give CharacterBody2D velocity in px/s, integrate acceleration with delta, then call move_and_slide() without arguments. Compare one second of travel at 30 and 120 render FPS.
- Shimmer while panning → isolate camera smoothing, fractional presentation and inherited filtering. For integer pixel art test nearest filtering and snap the final presentation only. Pan one tile at target resolution.
- Actions fire after reload → inspect InputMap, typed signal connections and buffered presses. Clear scene-owned buffers and replay one tap after two reloads.

Avoid per-frame prints. Record units, input mapping and exact version in docs/ARCHITECTURE.md. Run the room headless, then inspect an actual export.
