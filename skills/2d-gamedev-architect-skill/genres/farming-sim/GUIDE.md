# farming-sim

## First play

- Choice — Should crops grow while you wait or when you end the day?
- Default — Let the player end the day so they can explore at their own pace.
- Watch for — Hiding whether a plot was watered.
- Check — Water one of two plots. Only that crop advances overnight and a harvest pays once.

## Implementation reference

Slice: Till, plant, water and harvest one crop across a two-day cycle and sell it for gold. Separate calendar/day clock, tile-plot state table and shipping economy from tilemap visuals and NPC schedules.

- **Time & growth invariants:** Drive crop growth, stamina recovery and shop restocks from explicit day-rollover transitions, never wall-clock deltas. Watered state must reset predictably at dawn after applying one growth tick.
- **Economy & persistence:** Store seed cost, growth days, regrow flags and sell value in data tables so profit-per-day is auditable. Serialize plot grids, calendar date, season and inventory with schema versions and atomic saves at sleep/dawn.
- **Failure modes to catch:** Reloading right after dawn must never double-tick crop growth or double-pay shipping bin earnings; interacting with an out-of-season or fully grown plot must preserve valid tool/stamina state.
- **Engine verification:** Test day-rollover idempotency, stamina bounds and save/reload round-trips headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY pure reducers.
