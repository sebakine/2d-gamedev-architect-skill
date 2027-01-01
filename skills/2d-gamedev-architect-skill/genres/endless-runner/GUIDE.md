# endless-runner

## First play

- Choice — Tap to jump or swipe between lanes?
- Default — Try one tap and two spaced obstacles so a player can recover after landing.
- Watch for — Raising speed while teaching a new obstacle.
- Check — Clear both with separate taps. After a miss, retry starts at the original speed.

## Implementation reference

Slice: Sprint across procedurally sequenced obstacle chunks with escalating speed and clean retry. Separate speed curve, chunk generator/validator and object pool from parallax backgrounds.

- **Reachability invariants:** Define obstacle gaps and heights strictly as functions of current horizontal speed, jump arc duration and minimum human reaction time (`>= 300–450 ms` telegraphing). Never place an unavoidable wall-plus-pit combination at any speed tier.
- **Pooling & floating-point stability:** Recycle obstacle chunks from a fixed pool with zero runtime instantiation spikes; keep the player anchored near origin while scrolling chunks (or rebase world coordinates periodically) to avoid float precision drift during long runs.
- **Collision fairness & retry speed:** Bias hitboxes slightly forgivingly inside obstacle silhouettes and support instant one-button restart (`< 300 ms`) that resets speed, score, timers and active pools completely.
- **Failure modes to catch:** Verify minimum navigable clearance at maximum speed across 1,000 seeded chunk generations and confirm two consecutive deaths never leave stale obstacles on screen.
- **Engine verification:** Test seeded reachability invariants and clean pool resets headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY reducers.
