# First Session

Install GDA with **one** method: the [Claude Official Directory](https://claude.ai/customize/plugins/id/3b3d677e-1a5e-47b3-9bcd-b6aff29e142c%40anthropic-plugin-directory?via=directory), the [standalone ZIP](installation.md), `gda install --host cursor --root ../game`, or `npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill`.

Open a new session in your game root and describe your idea in plain language:

> *"Use GDA /pitch. I want to build a dark 2D exploration game. I have 8 hours a week and don't know which engine or visual style fits best. Help me plan without coding yet."*

GDA starts with one choice that changes play. Say “choose for me” to receive a short Game Brief with adjustable defaults. A brief stays in chat unless you ask to save it. Approve the build separately. Existing projects keep their engine and approved decisions.

## Try the first interaction

If you only want a plan, ask `/plan` what fits your available time. Keep the brief in chat. In a fresh session, paste only the approved decisions that are missing. For example, “One pond on a phone, tap when the float dips, playable muted, four hours, no shop.”

Before coding, settle any missing rules in `/arch`. For fishing, the round owns the catch count. A tap before the bite gives feedback without scoring. The first valid tap closes the bite immediately so a second tap cannot score. Decide whether returning to the pond keeps the catch.

Once approved, ask `/prototype` to build that interaction. Try it muted. Check the early tap, double tap and two returns against the agreed rule. If the count doubles, fix that before adding another fish. If no phone was available, keep touch on a real device marked untested.

For a larger project, move through `/plan`, `/arch`, `/prototype` (graybox proof), `/art` (production art/lighting/audio pass), `/juice`, and `/qa` (automated tests + real rendered screenshot inspection).

On an **existing game**, start read-only with `/doctor` or run the local Rust CLI (`gda doctor . --full` or `--rescue`, `gda analyze . --strict`, `gda slop . --strict`, `gda assets . --heuristics --json`, `gda audio . --strict`, or `gda next --intent "my game crashes"`).
