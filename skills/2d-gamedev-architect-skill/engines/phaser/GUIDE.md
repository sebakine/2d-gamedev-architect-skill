# Phaser

## Version notes · 2026-12-29

Read package.json and resolve phaser from the workspace lockfile or pinned browser import. A caret range is not an installed version. Examples below target 3.90.0. Verify other majors separately. Preserve the locked API.

## Gotchas

- Twice the score after restart → a Scene can restart after SHUTDOWN. Bind cleanup once per create, detach owned callbacks from external emitters with the original handler and context. Restart twice and count one response per event.
- Motion jumps after blur → update delta is in milliseconds. For manual velocity integrate delta / 1000 once. Arcade Physics already integrates its velocity. Reset stale input on resume and test collisions after tab switching.
- Blank deployed canvas → inspect failed asset requests at the real subpath and filename case before changing the loader.

Avoid frame logging and Phaser 2 APIs. Exercise resize, focus and restart in a browser. Compare one-second travel at two frame rates and record version, controls, units and target in docs/ARCHITECTURE.md.
