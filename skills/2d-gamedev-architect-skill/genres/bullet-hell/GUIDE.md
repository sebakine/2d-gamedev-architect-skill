# bullet-hell

## First play

- Choice — Survive a pattern or brush bullets for points?
- Default — Show one slow ring with a clear gap before adding scoring.
- Watch for — A hit area larger than its visible marker.
- Check — Pass the gap untouched. A near miss outside the core costs no health.

## Implementation reference

Slice: Survive a 45-second radial and aimed wave sequence with graze scoring. Separate fixed-tick bullet pool, pattern emitters and player/graze hitboxes from sprite rendering.

- **Hitbox & readability invariants:** Keep the player's lethal core visibly marked and smaller than the sprite silhouette (typically 25–40% of body width), surrounded by a larger graze sensor. High-contrast bullet silhouettes must read clearly over muted scrolling backgrounds.
- **Pooling & frame-time budgets:** Pre-allocate fixed-capacity bullet pools (e.g., 256–1024 active projectiles) with zero per-shot heap allocations during play; use swept/sub-stepped collision for fast projectiles so bullets never tunnel through the core.
- **Pattern fairness:** Enforce minimum safe corridor widths wider than the lethal hitbox plus reaction margin; spawn telegraphed warning cues before screen-edge lasers or aimed bursts.
- **Failure modes to catch:** One bullet passing through the graze ring must award graze score once (deduplicated by projectile ID); clearing bullets on bomb/phase transition must recycle every pool slot cleanly.
- **Engine verification:** Test swept hit detection, pool recycling and single-graze deduplication headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY reducers.
