# Accessibility & Readable UX

Build accessibility into controls, visuals, and HUD layout from `/pitch` and `/ui` onward — never as a `/release` retrofit.

## Visual Clarity & Contrast
- **Never color alone:** Pair every color signal (HP, locked/open gates, keycards, enemy telegraphs, rarity) with a distinct shape, icon, border, or animation.
- **Contrast floors:** Keep `>= 4.5:1` for body/HUD text and `>= 3:1` for interactive controls and hazard silhouettes.
- **Font glyph audit:** Verify every localized character (`áéíóúñ`, punctuation, icons) renders cleanly in-engine — zero missing-glyph `[]` tofu boxes.

## Input, Focus & Display Targets
- **Full keyboard + gamepad flow:** Every menu, pause screen, and retry prompt needs mouse-free focus navigation with clean focus restoration on modal close.
- **Remapping & comfort:** Support custom bindings (or dual defaults like `WASD` + Arrows, `Mouse` + `Q/E`), offer toggle alternatives for sustained holds, and avoid mandatory rapid mashing.
- **Touch & handheld:** Enforce `>= 44 pt` / `48 dp` hit targets inside OS safe areas. On Steam Deck (`1280×800`), verify readable text (`>= 9 px` height) and clear controller glyphs.

## Muted, Reduced-Motion & L10n
- **Muted playability:** Complete one muted run (`M`) proving HUD cues, flashes, directional indicators, and speaker captions convey every threat and state change.
- **Reduced motion:** Provide a toggle (`V` / Settings) disabling camera shake, chromatic aberration, and screen flashes while preserving crisp non-flashing feedback.
- **Scaling & localization:** Test containers at `200%` text scale and `30–50%` string expansion (ES/DE) with zero clipping or weapon/HUD overlap.
