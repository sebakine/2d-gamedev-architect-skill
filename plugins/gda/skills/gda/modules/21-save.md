# /save

Role: gameplay-engineer. Use agents/gameplay-engineer.md for the review criteria.

Specify explicit versioned schema fields (fixed primitive types, bounded sizes, never executable object graphs), storage locations and recovery rules in docs/SAVES.md. Keep authoritative reward or progression state server-side when competitive integrity matters.

Implement atomic write safety (write temporary file, flush, replace live file while retaining last verified backup) and run schema migrations only on copies. Verify five mandatory failure cases before shipping: round-trip fidelity, truncated/corrupted bytes, unknown future version, backup fallback after interrupted write and idempotent reload without duplicating granted items.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
