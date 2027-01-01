# top-down-rpg

## First play

- Choice — Recover a relic by talking or exploring?
- Default — Start with one nearby landmark and one quest giver so the return route is clear.
- Watch for — A quest that breaks if the item is found early.
- Check — Collect the relic before meeting the giver. The quest still finishes and a second conversation gives no extra reward.

## Implementation reference

Slice: Accept one quest, traverse an encounter zone, collect a relic and turn it in for a reward. Separate inventory ledger, stat/effect solver and quest state machine from dialogue UI and map objects.

- **Movement & combat invariants:** Normalize diagonal movement vectors (`length <= 1`) so diagonal speed never exceeds cardinal speed. Resolve attack hitboxes, knockback and invulnerability frames in simulation ticks, never animation callbacks.
- **Economy, scaling & status effects:** Store item tables, XP curves and status durations in data files. Enforce stack limits, non-negative currency and explicit status-effect refresh/stacking rules (refresh timer vs add stack).
- **Quest & idempotency checks:** Gate turn-ins by explicit quest state transitions (`Active -> Ready -> Completed`) so interacting twice or reloading at the NPC never pays duplicate rewards or consumes quest items prematurely.
- **Failure modes to catch:** Full inventory on quest reward must either hold the reward safely or prevent completion without losing the relic.
- **Engine verification:** Test inventory transactions, status expiration and idempotent quest turn-ins headless in Godot 4, Unity EditMode C#, Bevy ECS unit tests, Phaser or KAPLAY reducers.
