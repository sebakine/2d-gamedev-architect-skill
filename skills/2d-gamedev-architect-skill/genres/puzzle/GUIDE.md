# puzzle

## First play

- Choice — Solve by moving tiles or rotating them?
- Default — Use one move type with undo so experimentation is cheap.
- Watch for — Resetting the whole board after a mistake.
- Check — Undo restores every tile and the move count. The final move triggers success once.

## Implementation reference

Slice: Solve one deterministic mechanics puzzle with full undo and instant reset. Separate the pure board-state reducer, move history stack and win-condition evaluator from tweened tile animations.

- **Solvability & state-space invariants:** Verify every authored level has at least one valid move sequence (ideally verified by an automated BFS/DFS solver on small grids) and flag dead-end/unrecoverable states clearly so players can undo immediately.
- **Undo & reset determinism:** Store canonical snapshots or invertible move deltas on an unbounded/capped undo stack; undoing every move from any state must reproduce the exact initial board hash.
- **Input buffering & animation decoupling:** Allow players to queue the next discrete move while the previous visual tween finishes without desynchronizing logical tile coordinates from rendered sprites.
- **Failure modes to catch:** Rapid double-input, undo during win-trigger animation, or simultaneous beam/push interactions must preserve deterministic board hashes.
- **Engine verification:** Test solver reachability, full undo round-trips and simultaneous-rule edge cases headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY reducers.
