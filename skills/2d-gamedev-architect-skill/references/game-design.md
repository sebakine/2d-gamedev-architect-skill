# Game Design Craft & Scope Discipline

Build vertical slices around falsifiable player decisions, readable cause-and-effect, and honest scope.

## Core Loop & Invisible Tutorial
- **Meaningful trade-offs:** Give every mechanic or route a real tension (risk/reward, mobility/firepower, safety/greed). If one tactic dominates every room, raise its cost, add counter-pressure, or cut it.
- **3-step onboarding:** Teach via level geometry, not text walls: (1) **Introduce** with zero lethal penalty and clear feedback; (2) **Combine** with one existing skill under moderate stakes; (3) **Twist** or raise pressure before the climax.

## Impact & Combat Fairness
- **Impact triad:** Pair major actions with **anticipation** (`350–600 ms` enemy telegraph), **contact** (`25–50 ms` hitstop + knockback + flash + layered SFX), and **recovery** (readable opening window).
- **Fair loss & instant retry:** Players must see *why* they took damage at a glance, and retry (`R`) must reset in `< 1 s` with zero lingering state or duplicate audio.
- **Negative gates:** Every lock (door, portal, cooldown, keycard) needs visible + audible rejection when tried early and an automated test proving state stays unchanged.

## Balance & Scope Cadence
- Quantify `TTK`, hits-to-kill, damage, and recovery budgets in `data/balance.csv` rather than scattered magic numbers.
- Match scope to cadence: `jam` (24–72 h: 1 verb, 1 room, instant retry), `slice` (1–2 weeks: 1 cohesive playable level), `milestone`/`maintenance` (evidence-gated vertical slices).
- Park secondary ideas in `docs/ROADMAP.md` and reserve `25%` of time for integration, polish, and playtesting.
