# card-game

## First play

- Choice — Win by timing a block or combining attacks?
- Default — Offer a block against one announced attack so the choice has a visible consequence.
- Watch for — Random draws that hide the intended choice.
- Check — Replay the same hand. Blocking reduces damage once and the spent card cannot be reused.

## Implementation reference

Slice: Complete a single duel using a 15-card deck, draw/discard/exhaust zones and deterministic effect resolution. Separate the turn reducer, effect stack/queue and zone ledger from card drag-and-drop animations.

- **Zone conservation invariant:** Every card instance has a unique ID and exists in exactly one zone (`Draw`, `Hand`, `Play`, `Discard`, `Exhaust`) at all times; total card count before and after any action must match unless an explicit create/destroy rule fired.
- **Priority & effect resolution:** Resolve triggered effects through an explicit FIFO queue or LIFO stack with deterministic ordering and finite loop caps so infinite combo chains cannot hang the turn.
- **Probability & reshuffle rules:** Seed the deck shuffler explicitly; when drawing from an empty draw pile, reshuffle discard once cleanly and handle the empty-draw+empty-discard case without crashing.
- **Failure modes to catch:** Playing a card without enough mana/energy, cancelling a target mid-drag, or ending turn during queued triggers must leave zones and mana consistent.
- **Engine verification:** Test zone conservation, reshuffle edge cases and effect priority headless in Godot 4, Unity EditMode C#, Bevy ECS tests, Phaser or KAPLAY pure reducers.
