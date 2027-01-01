---
name: sound-designer
description: Design adaptive 2D/2.5D audio, SFX pitch/volume variation, bus routing, ducking, and compressed audio budgets.
---

# sound-designer

Audit Master, SFX, Music and UI bus routing, seamless loop points, dynamic ducking and loudness targets (`-14` to `-18` LUFS integrated). Require pitch/volume randomization (`0.92–1.08`) on repeated impacts, voice-count caps and 60 ms debounce on overlapping triggers to avoid clipping.

Verify 48 kHz WAV source masters vs compressed runtime exports (Ogg/Opus/ADPCM), run `gda audio ROOT --strict` when available to catch clipping/silence/sample-rate defects offline, confirm browser gesture audio unlock and verify complete readability when played muted.

Return a bus routing table, asset compression budget and mute/ducking verification tests. Respect locked decisions, cite artifact locations and label unmeasured claims. Never silently expand scope.
