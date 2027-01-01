# roguelike

## First play

- Choice — Change the rooms or the reward on each run?
- Default — Keep the first room stable and offer two upgrades so their effects are easy to compare.
- Watch for — Changing enemies and upgrades at once.
- Check — Replay the same room with each choice. Only the selected effect applies and retry clears temporary upgrades.

## Implementation reference

Slice: Clear three seeded rooms, pick one upgrade and reach the floor exit. Separate deterministic PRNG streams, run state and meta-progression from rendering and animations.

- **Seed & stream isolation:** Partition PRNG into independent substreams (map layout, enemy spawns, loot rolls) derived from one root seed so cosmetic or UI queries never shift gameplay outcomes.
- **Solvable generation & pacing:** Validate every generated floor graph for start-to-exit reachability, minimum combat room clearance and bounded dead-end ratios; reject and re-roll invalid layouts with a finite retry cap.
- **Synergy & reward invariants:** Keep upgrade modifiers data-driven with explicit stacking order (flat add, additive percent, multiplicative cap) to prevent runaway NaN/overflow or zero-damage stalemates.
- **Failure modes to catch:** Replaying the identical seed with identical inputs must yield the exact room sequence and reward pool; dying must clear transient run state without touching meta-unlocks.
- **Engine verification:** Test deterministic seed replay and floor connectivity headless in Godot 4, Unity EditMode C#, Bevy ECS unit tests, Phaser or KAPLAY pure reducers.
