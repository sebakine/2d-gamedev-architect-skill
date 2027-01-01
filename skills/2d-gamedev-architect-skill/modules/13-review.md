# /review

For a focused review, inspect the requested change and one adjacent risk. Return findings in chat, ordered by player impact, with location, reproduction, evidence and the smallest useful test. Preserve files. Only generate a reviewer bundle for an explicitly requested formal review.

## Visual Review

Start with the player's next decision. On a real frame, identify the player, threat, goal and most important UI cue before reading the code. If all you have is source, request one capture at target size or capture it when authorized. Mark visual quality untested until seen.

- Inspect at actual play size. Compare the quiet and busiest moments if available. Check foreground separation, overlapping effects, readable text, safe edges and whether color alone carries meaning. On touch screens check finger coverage. Use only relevant checks.
- Point to one location and consequence, e.g. “The white timer disappears against the top-right cloud, hiding the deadline.” Suggest the smallest correction, such as a dark backing. Preserve the art direction.
- Retest the same scene, camera and viewport. For motion or flashing require a sequence. One still cannot prove timing. Report the top issue first and separate observed obstacles from taste. For a focused review stop here.

For a playable milestone use one compact table. Mark each row pass, fail or untested with build, target and evidence. A missing capture is untested. Never average away a blocker.

| Area | Observe |
|---|---|
| Play | Time to first meaningful action, unaided completions/attempts, rejection before unlock, win/loss and two clean retries. Separate tester feedback from your inference. |
| Visual | Inspect real frames at target resolution during motion and at the busiest moment. Check silhouette, hazards, contrast, edge artifacts, HUD clipping and reduced motion. |
| Technical | Compare p95 frame time with the agreed budget (1000 / target FPS in ms), errors and listener counts before/after retries. Verify save and reload where relevant. |
| Sound | Check cues, loops, mute and a visible alternative for essential cues. |

Use comparable scenes and conditions for before/after claims. For independent reviews provide requirements, changed artifacts, constraints and captures without author rationale. Label solo passes `self-review`. Flag crashes, lost progress and unreachable goals first. State what remains untested.
