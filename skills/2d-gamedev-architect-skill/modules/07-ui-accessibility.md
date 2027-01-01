# /ui — bind views to state changes

For existing games without state, trace the relevant behavior first. Give advice in chat. Before implementation confirm the loop, scope and ownership from evidence and the user. Stop for structural decisions rather than guessing.

Present screen transitions, focus order, event payloads and accessible alternatives in chat (write `docs/UI.md` when requested or locking UI specs). Model Title → Playing ↔ Paused and Playing → Results → Playing. Restore previous focus on dialog close. Block gameplay actions while modal input owns focus.

Use a presenter per widget. Bind on mount, receive the current immutable snapshot once through a replaying subscription, update only on change and dispose on exit. Never query gameplay from Update, _process or the render loop. Example Web port and binding

```typescript
type Health = Readonly<{ current: number; maximum: number }>;
type Dispose = () => void;
interface HealthStream {
  subscribe(listener: (value: Health) => void): Dispose;
}

export function bindHealth(source: HealthStream, label: HTMLElement): Dispose {
  return source.subscribe(({ current, maximum }: Health): void => {
    label.textContent = `${current} / ${maximum}`;
  });
}
```

Godot Control and Unity UI presenters subscribe to HealthChanged and request an initial snapshot after binding. Unsubscribe on exit or disable. Keep localization in the view. Use bitmap fonts at integer multiples, snapped baselines, nearest filtering and a scalable fallback for missing glyphs. Test accents and 200% text with reflow.

Map keyboard, pad and touch into shared actions. Use separate pointer IDs for move and jump, release on cancellation, blur and pause. Start with 48 dp touch targets on Android, 44 pt on iOS and 44 CSS px on Web. Keep controls inside safe bounds and offer handedness swap, remapping and toggle alternatives to holds.

Persist captions with speaker cues, independent volume, flash reduction, motion reduction and shape cues for color states. Verify keyboard-only navigation, simultaneous move+jump, mute, high contrast, rotation and three reopens without duplicate events. Record failing device and screen in Blocker.
