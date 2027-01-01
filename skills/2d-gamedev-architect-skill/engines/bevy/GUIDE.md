# Bevy

## Version notes · 2026-12-29

Inspect workspace Cargo.toml, Cargo.lock, features and resolved Bevy crates. In 0.17 buffered communication uses Message and triggered observers use Event. Check the matching migration guide before translating older examples. Preserve locked versions.

## Gotchas

- Missing or repeated input → FixedUpdate may run zero or multiple times per rendered frame. Buffer edges, consume once and order producer before consumer. Step a test with zero and two ticks.
- Panic on scene change → test queries with zero, one and two matches. Handle the locked API's fallible single-result method and avoid unwrap in gameplay. Check OnEnter and OnExit cleanup.
- Jitter → integrate simulation velocity once with fixed time. Interpolate presentation in Update without applying delta to absolute poses.

Use small plugins, components and resources. Keep rendering out of headless ECS tests with MinimalPlugins. Avoid frame logging. Run cargo test --locked before a windowed smoke test. Record version, schedules and input in docs/ARCHITECTURE.md.
