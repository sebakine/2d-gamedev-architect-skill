# /doctor

## Game Doctor — read-only triage

Inspect the symptom, root and engine marker before asking about missing triggers. Without files give one safe reproduction step and request a minimal redacted excerpt.

Run read-only `gda doctor ROOT --full --json` on the game directory for state, architecture, slop, PNG and WAV findings. Use --rescue for extraction order. Exit 1 signals findings, 2 input error. Check warnings even on success. Without GDA inspect markers and use scripts/doctor.py only with state. Cite paths. Separate missing tools/state from defects. Stop on conflicting decisions. Write docs/DIAGNOSIS.md only on request.

Inspect commands first. When authorized, reproduce via focused test or play in an isolated copy. Otherwise give the check as untested. Static evidence alone cannot prove runtime behavior.

Follow the first broken step from launch → input → rule → visible or audible response → retry. Check one plausible hidden cause, chosen by symptom:

- Empty screen or missing sprite — compare the first load error with the exact path and case. For a checkerboard, inspect actual alpha before blaming the renderer.
- Double score after retry — compare one pickup before and after two restarts. Trace listener registration and teardown before changing the points formula.
- Distorted sound — compare the isolated clip with one in-game trigger. Separate clipped samples from overlapping voices.
- Stutter — compare the same input on a clean start and a retry. Request frame times if unavailable. An average FPS alone cannot isolate spikes.

Prioritize crashes, lost progress and impossible goals over warnings. Never risk a real save to reproduce a bug. Report one observed symptom with evidence (file, finding ID or reproduction), one hypothesis and the smallest check that could disprove it. If clear, state coverage and gaps. Only fix when asked, then repeat the same check and report before/after.

For debt inspect the analysis already returned or run `gda analyze ROOT --json`. Verify cycle edges, responsibility markers and Godot UID/import resolution at source. Counts and 500+ lines are leads. Inventory excludes generated directories and transitive resolution.

Use --markdown for requested reports, --index only for requested caching. Confirm estimated RGBA8 memory on device.
