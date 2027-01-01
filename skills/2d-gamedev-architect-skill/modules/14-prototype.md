# /prototype

Use the approved brief or chat and existing controls. Check scope, contracts and permission to build. For planning or read-only requests, describe the test and stop before edits. Keep the chosen engine and creative direction.

Prove the risky interaction first on the intended target. Connect input to a visible response before adding content. If the trial fails, simplify within scope and retest. Ask before changing the core decision. Leave deferred features out.

Build the smallest playable slice with input, a decision, a goal and a return path. Separate deterministic simulation from rendering so rules stay testable in `<= 4` clean folders (no empty scaffolding). Read `docs/LESSONS.md` only if it exists.

**Quality vs graybox boundary**:
- For a **multi-week vertical slice**, keep `/prototype` as an internal geometry graybox and upgrade visuals/audio in `/art` and `/juice` before showing players.
- For an **approved offline HTML5 build**, deliver a **double-click runnable HTML5 build (`file://` ready, zero terminal required)** with cohesive illustrated/styled visuals, clear silhouettes, crisp layered sound (`M` mute) and at least one verified rendered browser screenshot — never flat untextured coder-art boxes.

Run the agreed checks on a disposable profile. Report expected vs observed and pass, fail or untested for each. Include the shortest reproduction for failures.
1. Clean start with responsive input and zero console/runtime errors.
2. Boundary input and visible feedback. For fishing, an early tap awards nothing and a bite scores once, even on a double tap. Check the cue with sound muted.
3. Reach each defined ending and check input afterwards. For open play reach a milestone and return without inventing a loss.
4. Retry twice. Check transient state resets, intended progress survives and one input still produces one response. Use a fixed seed when exact spawn positions matter.

Include controls, run/test commands and observed results in the handoff. Save `docs/PROTOTYPE.md` only if requested. Report evidence and remaining risk. Only with agreed tracking, keep unresolved work in Blocker and set Next to `/art` or the next testable action.

## Let the creator try it

End with a short play card in their language. Give the tested launch command and working directory or exact editor steps, first control, expected response, how to retry or return, and one question about the feel. For example, “Tap once at the edge. The cat should land on the next roof. Miss a jump and tap Retry. Was it clear when to jump?” Use the actual game controls. Never invent a link or claim a run you could not perform. For a blocked launch, give the first missing prerequisite and one check the user can do. For developers, include the repeatable test and observed result.
