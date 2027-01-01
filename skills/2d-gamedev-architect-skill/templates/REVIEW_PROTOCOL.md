# Evidence format

Use a new directory under docs/reviews per revision and round. Write one JSON object per reviewer file. Use the same revision string and scope of work for all participants in a round. Example for format only:

```json
{
  "revision": "room-build-17",
  "reviewer": "qa-engineer",
  "mode": "self-review",
  "scope": "Checkpoint retry on desktop. Touch not tested.",
  "findings": [
    {
      "id": "QA-01",
      "severity": "high",
      "status": "open",
      "summary": "Key count increases after reload",
      "location": "inventory.gd:42",
      "evidence": "Save with 1 key. Reload twice. Expected 1, observed 3.",
      "action": "Restore inventory once and replay both reloads."
    }
  ]
}
```

Use unique reviewer names and globally unique finding IDs within each round. Keep IDs across revisions. Use independent only when the reviewer had fresh context, otherwise self-review. Every field is required. Use single-line text. Empty findings are valid only after recording scope and limitations.

Severity: critical for data loss or unsafe release, high for a broken core path, medium for recoverable regressions, low for minor polish. Status: open for reproduced issues, unverified for hypotheses or missing tests, verified for retested fixes. Verified evidence must describe the retest outcome. Never remove a finding to clear a gate.

Run gda report FILE1.json FILE2.json for Markdown or append --json for automation. Use explicit files from one revision. Exit 1 means at least one unresolved critical or high finding. Exit 2 means invalid input. A zero exit does not establish coverage. Without the CLI, list reviewers, coverage gaps and all findings sorted by severity manually.
