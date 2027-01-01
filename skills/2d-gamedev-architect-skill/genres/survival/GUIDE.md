# survival

## First play

- Choice — Prepare for darkness or ration food?
- Default — Light one shelter before dusk so there is one visible deadline.
- Watch for — Draining several resources before teaching the first.
- Check — Find fuel before dusk, light the shelter and survive. An empty lamp cannot protect the player.

## Implementation reference

Slice: Gather resources, craft one shelter/light tool and survive a 60-second nightfall cycle. Separate survival meters, day-night clock, crafting recipes and container inventories from world rendering.

- **Resource pressure & decay invariants:** Run hunger, warmth, oxygen and fuel drain on fixed simulation ticks with explicit clamping `[0, max]`. Freeze all meter drains cleanly when paused, in menus or during scene transitions.
- **Crafting & consumption atomicity:** Validate all required ingredients before deducting anything; craft and consume in one atomic transaction so partial failure never destroys inputs without producing output.
- **Escalation & recovery:** Give clear visual/audio warnings before lethal thresholds (e.g. 25% warmth/fuel) and ensure recovery actions (eating, lighting fire) cancel impending death ticks reliably.
- **Failure modes to catch:** Pausing on the final tick before nightfall or crafting with exact-count stacked materials must never double-drain meters or leave negative/zero-count phantom stacks.
- **Engine verification:** Test fixed-tick drain, pause isolation and atomic crafting headless in Godot 4, Unity EditMode C#, Bevy `FixedUpdate` ECS tests, Phaser or KAPLAY reducers.
