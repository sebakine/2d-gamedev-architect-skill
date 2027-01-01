# visual-novel

## First play

- Choice — Change a relationship or reveal a secret?
- Default — Give one choice a visible reaction in the next line so the player can see its effect.
- Watch for — Different buttons that always produce identical consequences.
- Check — Replay both choices. Check the reaction, the ending and that a new story clears the earlier choice.

## Implementation reference

Slice: Play a branching dialogue scene with two tracked relationship/story flags and two distinct endings. Separate the dialogue graph, condition evaluator, flag store and localization table from portrait/textbox presentation.

- **Graph & reachability invariants:** Store nodes, speaker IDs, conditions and choice targets in structured data (`json`/`csv`), never hardcoded UI scripts. Validate statically that every jump target exists, every ending is reachable from valid flag assignments and no unintended infinite loops exist.
- **Localization & presentation decoupling:** Reference dialogue text by stable string keys; verify every branch renders cleanly with 30–50% longer translated text and fallback glyphs without clipping choices.
- **Save, rollback & skip state:** Snapshot the exact node ID, flag table, visited-line set and active audio/portrait state so players can save at any choice, roll back cleanly and skip only previously seen lines without skipping condition side effects.
- **Failure modes to catch:** Loading a save mid-branch must restore exact flags, background music and speaker portraits without re-firing one-time stat/flag mutations.
- **Engine verification:** Test graph reachability, condition evaluation and save/rollback idempotency headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY pure reducers.
