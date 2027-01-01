# KAPLAY

## Version notes · 2026-12-29

Resolve kaplay using package.json plus the active lockfile or exact browser import. Check global versus context mode. Match the installed API. Do not splice legacy Kaboom or v4000 examples into a 3001.0.19 project.

## Gotchas

- Motion slows on faster displays → PosComp.move takes pixels per second. Pass speed directly. Use dt() once for manual position increments. Compare one-second travel at two frame rates.
- Extra shots on restart → inspect persistent subscriptions. Cancel owned timers, tweens and external handlers on scene leave. After two restarts one tap must produce one shot.
- Silent first visit → unlock browser audio on a user gesture, then verify mute and resume on an actual touch device.

Serve modules over HTTP. Exercise touch cancellation, focus loss and restart. Avoid logging inside onUpdate. Record version, input, units and deployment base in docs/ARCHITECTURE.md.
