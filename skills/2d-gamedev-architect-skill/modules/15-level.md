# /level

For existing games without state, trace the relevant behavior first. Give advice in chat. Before implementation confirm the loop, scope and ownership from evidence and the user. Stop for structural decisions rather than guessing.

Role perspective: `level-designer` (open `agents/level-designer.md` only for a specific gap).

Design the level on an explicit tile/coordinate grid following the teach → safe practice → twist → mastery arc. Validate every gap, ledge height and sightline against measured `/arch` movement reach and camera bounds before placing art.

Present the layout in chat (save `docs/LEVEL.md` when requested or tracking level specs) containing:
- Grid coordinates for spawn, hazards, checkpoints, interactive triggers and exit.
- Shortest optimal path, novice hesitation path and recovery path after a missed attempt.
- Verification that the level is completable without optional pickups, has zero blind landings outside camera sightlines, zero one-way soft locks and retry recovery under 1 second.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
