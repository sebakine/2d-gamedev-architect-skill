# platformer

## First play

- Choice — Tap for a fixed jump or hold to jump higher?
- Default — Start with one forgiving gap and a tap that clears it. Teach held jumps later.
- Watch for — Landing beyond the camera edge.
- Check — See the landing before takeoff, clear it with one tap and retry a miss at the same ledge.

## Implementation reference

Slice: Cross three distinct ledges and reach the exit. Separate ground/wall sensors, jump buffer/coyote timers and kinematic resolution from sprite animation.

- **Feel & boundary invariants:** Start with 90 ms coyote time, 120 ms jump buffer, 1.5–1.8× fall gravity multiplier and terminal velocity cap. Require variable jump cut on early button release and corner-correction nudges on ceiling clips.
- **Slopes & moving platforms:** Snap grounded motion to slopes up to 45° without sliding when idle; inherit platform delta cleanly at fixed ticks without double-applying velocity on jump-off.
- **Failure modes to catch:** Walking off a ledge and jumping at 89 ms must launch, 91 ms must fail; landing with a 119 ms pre-press must trigger jump, 121 ms must not; jumping while touching a wall must never consume double jumps unexpectedly.
- **Engine verification:** Test pure jump/coyote/slope transitions headless in Godot 4 (`RefCounted`), Unity EditMode C#, Bevy `FixedUpdate` ECS unit tests, Phaser or KAPLAY simulation reducers before tuning visuals.
