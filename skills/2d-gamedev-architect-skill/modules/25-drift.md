# /drift — compare promises with behavior

Select a named design section and build revision. Keep source and design unchanged. List each measurable rule and its expected result. Run gda analyze ROOT --json when available to locate missing GDA-Requires paths. Otherwise resolve explicit paths within the game root manually. A missing or excluded file is a lead.

Trace each rule from input through state transition to visible outcome. Cite source lines, fixture and observed output. Classify matches, likely stale design, likely implementation defect or insufficient evidence. Check configuration overrides and generated assets before calling a mismatch. Identify covered rules and gaps in chat.

Example: a 120 ms input buffer should accept a press 119 ms before landing and reject one 121 ms before landing. Capture actual fixed tick timings. If timing resolution masks the difference, mark unverified.

Suggest /resolve for disputed rules. Only for a requested report use templates/REVIEW_PROTOCOL.md and return the saved path.
