# /prototype

Role: gameplay-engineer. Use agents/gameplay-engineer.md for the review criteria.

Build the smallest graybox with input, obstacle, goal and reset using placeholder geometry and no polish assets. Follow the active engine guide under `engines/` and confirmed `/arch` contracts so simulation rules stay decoupled from presentation from day one. Read the project lessons log under `docs/` first to avoid repeating known engine pitfalls.

**Graybox boundary**: `/prototype` proves mechanics, controls and win/loss flow internally — it is **never** a presentable vertical slice. Before showing a finished build to players or entering `/release`, route through `/art` (Production Art, Lighting & Audio Pass) and `/juice`.

Verify four observable transitions before leaving graybox:
1. Clean start with responsive input and zero console/runtime errors.
2. Prerequisite rejection (such as touching a locked exit without the key changing nothing).
3. Complete win state and complete loss state.
4. Two consecutive full restarts with identical initial coordinates, timers, counters and active listeners.

Report controls, run/test commands and observed results in chat (writing docs/PROTOTYPE.md when requested) and, when tracking lessons is agreed, log discovered engine quirks in the project lessons log under `docs/`. Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to `/art` or the next testable action.
