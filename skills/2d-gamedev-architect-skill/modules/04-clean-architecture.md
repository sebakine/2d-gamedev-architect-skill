# /arch — isolate the simulation

Present contracts in chat. Save `docs/ARCHITECTURE.md` only on request or with agreed tracking. For a single interaction, name one state owner, allowed input, rejection, visible response and reset. Reuse existing code. Avoid extra layers for a single owner. Map the confirmed loop to commands, authoritative transitions, events and subscribers. For example InputSource → JumpIntent → Motor → landed → Locomotion → changed → Animator. When endings exist a separate LevelFlow FSM can own Ready → Playing → Won/Lost → Ready. For open play define the milestone and what persists on return. Reject input outside Playing and clear queued commands on reset.

Under Godot `features`, Unity `Assets/Game/Features`, Web `src/features`, or Bevy `src/features` (or ECS plugin modules), keep deterministic domain rules separate from engine I/O. Only the composition root wires dependencies. Inject sensors and clocks so rules test headlessly. Keep ports narrow and preserve their units and ordering across adapters. Add new listeners without editing rules.

- Godot 4 — bind typed signals once in the scene root, disconnect on exit. CharacterBody2D owns motion, separate Area2D nodes report overlaps.
- Unity — wire plain C# events or scoped ScriptableObject channels on enable and remove on disable. Rigidbody2D adapter owns physics. Avoid mutable global assets.
- Web — inject a per-level typed EventBus with on returning a disposer. Bind Phaser scene shutdown or KAPLAY scene exit to cleanup. Queue input for fixed ticks, render independently.
- Bevy (Rust ECS) — isolate pure domain rules in plain Rust structs/functions tested with `cargo test`, wire ECS `Plugin` systems on `FixedUpdate` / `Update` with explicit `States`, handle `Query::single()` errors explicitly, and clean up `DespawnOnExit` entities on state resets.

## Physics contract

For a platformer use down-positive design coordinates. Given height h=3 tiles, apex t=0.4 s, ascent gravity 2h/t²=37.5 tiles/s² and launch velocity −2h/t=−15 tiles/s. Fall at 1.6× gravity capped at 24 tiles/s. Invert Y for an up-positive adapter. Integrate velocity with fixed dt. Pass velocity in engine units per second to velocity APIs, displacement only to displacement APIs.

On press store a 120 ms expiry. Refresh a 90 ms grace deadline while grounded. At a fixed tick launch if buffered and grounded or within grace (buffer required in both cases), then consume both and disarm until actual landing. Ignore stale floor contact on launch. Check again after collision for buffered landing. Test 89/91 ms ledge and 119/121 ms pre-landing boundaries. Tune measured apex within one simulation step. For top-down play replace jump rules with normalized acceleration and braking.

Hitbox emits attack ID, target and damage request. Hurtbox filters masks and forwards to Health, which checks immunity, deduplicates by attack and victim until attack end, clamps HP and emits one DamageApplied. Never apply damage from animation callbacks.

## Equivalent domain FSMs

Save as `locomotion.gd` in Movement/Domain. Resolve after contact and launch have been reconciled.

```gdscript
class_name Locomotion
extends RefCounted

enum Mode { GROUNDED, RISING, FALLING }
signal changed(previous: Mode, current: Mode)
var _mode: Mode = Mode.GROUNDED

func resolve(grounded: bool, vertical_speed: float) -> Mode:
    var next: Mode = Mode.GROUNDED
    if not grounded:
        next = Mode.RISING if vertical_speed < 0.0 else Mode.FALLING
    if next != _mode:
        var previous: Mode = _mode
        _mode = next
        changed.emit(previous, next)
    return _mode
```

Save as `Locomotion.cs`. Use the same down-positive convention at this boundary.

```csharp
using System;

public sealed class Locomotion
{
    public enum Mode { Grounded, Rising, Falling }
    public event Action<Mode, Mode> Changed = delegate { };
    private Mode current = Mode.Grounded;

    public Mode Resolve(bool grounded, float verticalSpeed)
    {
        Mode next = grounded ? Mode.Grounded
            : verticalSpeed < 0f ? Mode.Rising : Mode.Falling;
        if (current == next) return current;
        Mode previous = current;
        current = next;
        Changed(previous, current);
        return current;
    }
}
```

Listeners may enqueue commands for the next tick only. Test walking off a ledge, apex, repeated samples and landing. Record each event's owner, payload units, lifetime and disposal site. Set Contracts=confirmed only after review. Hand off the first approved interaction and boundary check. Building needs separate authorization.
