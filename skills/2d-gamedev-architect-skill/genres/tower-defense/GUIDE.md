# tower-defense

## First play

- Choice — Choose where to build or when to upgrade?
- Default — Show the path and offer two tower positions before the first wave so placement matters.
- Watch for — Starting the wave before showing range.
- Check — Preview both ranges. Cancelling costs nothing and a confirmed tower fires only within range.

## Implementation reference

Slice: Defend one path against three escalating waves using two distinct tower roles. Separate path/grid occupancy, wave scheduler, targeting priority and economy ledger from projectile visuals.

- **Pathing & placement invariants:** Validate tile buildability atomically against path blockage (if mazing is allowed, reject any placement that leaves zero path from spawn to goal). Recompute flow fields or waypoints only on grid mutation.
- **Targeting & simulation determinism:** Define deterministic tie-breakers for targeting modes (`First`, `Last`, `Strongest`, `Closest`) using monotonic entity IDs so identical placements reproduce identical wave outcomes across frame rates.
- **Cost/efficiency balance:** Model tower DPS-per-cost, range coverage and wave total HP in data tables (`data/balance.csv`). Confirm wave 1 is clearable with starting gold and verify sell-refund math never creates infinite-gold loops.
- **Failure modes to catch:** Simultaneous projectile arrival on a dying enemy must grant bounty exactly once and never underflow enemy HP or leak orphaned homing shots.
- **Engine verification:** Run headless wave simulations and placement/bounty checks in Godot 4, Unity EditMode C#, Bevy `FixedUpdate` ECS tests, Phaser or KAPLAY reducers.
