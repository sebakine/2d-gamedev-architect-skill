# /security — decide whether to ship

Present trust boundaries in chat (write `docs/RELEASE.md` when preparing a release). Separate casual offline tampering, accidental corruption and adversarial online clients. Binary serialization alone provides no integrity. HMAC-SHA256 authenticates bytes with a shared secret and provides no confidentiality or public signature. Use maintained platform libraries. See [OWASP key storage guidance](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html).

## Save contract

1. Validate a snapshot against the game schema. Encode a bounded binary record with explicit primitive types, never executable object graphs. Example envelope in big endian order: magic GSV1 (4 ASCII bytes), schema u16, key ID u16, account ID (16 bytes), monotonic revision u64, payload length u32, payload (≤1 MiB), tag (32 bytes).
2. Compute HMAC-SHA256 over every byte preceding the tag using a dedicated random 32-byte secret. Write a temporary file, flush and atomically replace where supported. Retain the last verified backup. On Web use a transactional store.
3. On read bound total size, check exact length and allowlisted key ID before allocation. Compare the recomputed tag using the library's constant-time verification operation before payload decoding or migration. Reject wrong account, unsupported schema and invalid ranges. On failure preserve evidence without private payloads, try a verified backup and offer recovery.
4. Enforce currency bounds, inventory ownership, quest prerequisites, finite coordinates and valid checkpoint IDs. For online play the server derives rewards from validated transitions, checks authorization and atomically updates the revision with the reward. Reject stale revisions and repeated transaction IDs. A valid old tag alone cannot prevent rollback.

Keep authoritative keys in a server secret manager. Rotate by ID with a bounded verification window and reissue on valid migration. Never embed signing secrets in JavaScript, WebAssembly, mobile resources, logs or bundled environment files. Mobile platform keystores can deter casual local edits but cannot establish server trust. Browser-only saves remain user-controlled. Support offline practice without granting trusted leaderboard or purchase state.

## Release evidence

For each check record build hash, target, owner, evidence and pass/fail/untested.

- [ ] Round-trip, altered payload/tag, truncation, old schema migration, replay, power loss and backup recovery tested.
- [ ] Clean install, upgrade, offline launch, background/resume, touch, safe area, keyboard and accessibility smoke tests pass.
- [ ] Target performance budget and both level outcomes verified. No unresolved blockers.
- [ ] Remove debug menus, QA bridge and secrets. Check permissions, data disclosures, asset licenses, credits and age rating.
- [ ] Verify HTTPS, MIME/compression headers and cache upgrade for Web. Verify package ID, version, signing and device install for mobile.
- [ ] Archive reproducible build inputs, private symbols, checksums, release notes and rollback build. Rehearse restoring compatible saves.

Mark HOLD for missing required evidence. Document why any check is inapplicable. Record READY only after all applicable checks pass. Keep release authorization separate. Set Blocker and Next without publishing.
