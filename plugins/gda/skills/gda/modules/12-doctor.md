# /doctor

Role: performance-engineer. Use agents/performance-engineer.md for the review criteria.

Inspect engine root markers and `docs/STATE.md` in read-only mode. Cite marker paths, distinguish missing state from corruption and stop before changing conflicting decisions. A passing metadata check does not prove gameplay correctness. Separate missing tools from defects. Compare symptoms with target budgets. Present reproducible checks and prioritized blockers in chat; write docs/DIAGNOSIS.md only when requested.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.

For technical debt requests perform a read-only inventory of project files. Treat file counts and scripts above 500 lines as leads. Inspect a cited file before recommending an extraction. Verify missing Godot paths against UID resolution and imports. Never equate file length with a defect. Inventory excludes generated directories and does not resolve transitive dependencies.

Keep architecture analysis read-only and report findings in structured Markdown. Inspect cycle edges at their import sites. Verify each responsibility marker before splitting a controller. PNG estimates assume uncompressed RGBA8 without mipmaps. Confirm actual residency on device.
