# Game Architecture Patterns

Isolate deterministic simulation from engine nodes, rendering, audio, and UI so gameplay stays headless-testable and refactor-safe.

## 3-Layer Feature Boundaries
- **Domain (`domain/`):** Pure deterministic state, kinematics, combat math, inventory, and progression invariants. Zero rendering, window, audio, or filesystem imports — unit-testable in milliseconds.
- **Application (`app/`):** Fixed-tick orchestration, input buffers, port interfaces, and typed domain events (`Message` in Bevy 0.17, typed signals in Godot 4, C# events in Unity).
- **Adapters (`adapters/`):** Engine input, 2D/2.5D rendering, HUD binding, audio playback, and disk I/O. Never bury win/loss rules inside UI buttons or animation callbacks.

## Composition, FSMs & Hygiene
- **Ownership:** Prefer small components or pure ECS Components/Resources/Systems over deep inheritance. Keep scripts `< 500` lines (`gda analyze --strict`).
- **Explicit FSMs:** Model exclusive modes (`Playing/Won/Lost`, `Patrol/Telegraph/Attack/Dead`) as enums with guarded transitions and `OnEnter`/`OnExit` cleanup — never boolean soup.
- **Reset & pooling:** Disconnect/despawn listeners on exit and verify **two consecutive clean resets** in tests. Pre-allocate pools for bullets, sparks, and damage numbers to prevent GC spikes.

## Versioned Atomic Saves
- Persist an explicit `schema_version` with bounded primitive fields (never raw engine graphs or pickles).
- Write to a sibling temp file, flush, and atomically rename (with Windows retry backoff).
- Migrate old versions on a copy first, keep backups until validated, and offer clean recovery on corrupt/truncated files instead of crashing or wiping progress.
