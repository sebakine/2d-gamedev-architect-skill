# /plan — playable milestones with studio gates

Roles: `producer` + `game-designer`. Use the approved GDD under `docs/` for acceptance, cadence, visual/audio direction and capacity budget. Read the project lessons log under `docs/` so known technical traps are budgeted up front.

Write docs/ROADMAP.md structured to match the agreed cadence (**jam** daily blocks, **slice** two 7-day sprints, **milestone** multi-week iterations, or **maintenance** targeted patch). Keep work in progress to one active item per owner and split any task larger than half the iteration's usable capacity. Reserve 25% of hours for integration, visual/audio craft and verification.

Explicitly separate three milestone gates in the plan so graybox code is never mistaken for a finished game:
1. **Graybox Mechanics Proof (`/prototype`)**: Decoupled domain contracts + playable loop, win/loss, negative prerequisite gate and clean restarts.
2. **Production Art, Lighting & Audio Pass (`/art` + `/juice`)**: Real sprites/textures (zero placeholder coder-art), normal maps/lighting/shaders matching the approved art track, layered 48 kHz audio buses and game feel.
3. **Cross-Discipline Studio Gate (`/review` + `/qa`)**: Automated tests + static architecture/anti-slop audit + **live rendered screenshot inspection** across key chambers/states before presenting the build as complete.

Example for a 15-hour vertical slice (replace with actual game tests):

| ID | Milestone | Depends on | h | Status | Acceptance |
|---|---|---|---:|---|---|
| A1 | Graybox | none | 2 | Ready | Domain contracts documented; blank room boots cleanly on target |
| A2 | Graybox | A1 | 3 | Backlog | Core movement/combat + negative gate verified by headless tests |
| A3 | Graybox | A2 | 2 | Backlog | Win, loss and two consecutive restarts preserve clean state |
| B1 | Art & Audio | A3 | 3 | Backlog | Approved art track, lighting/shaders, layered audio buses & HUD wired |
| B2 | Polish | B1 | 2 | Backlog | Feedback respects mute (`M`) and reduced motion (`V`) |
| B3 | Studio Gate | B2 | 3 | Backlog | Real engine screenshots inspected + strict GDA/QA gates pass on target |

Move tasks `Backlog -> Ready -> Doing -> Verify (build/evidence) -> Done`. Return failed checks to `Doing` and, when tracking lessons is agreed, log resolved defects in the project lessons log under `docs/`.

Present the complete milestone plan to the user for **explicit approval** before advancing to `/arch` or writing gameplay code. Set `Sprint`, `Task` and `Next` to the first actionable item once approved.
