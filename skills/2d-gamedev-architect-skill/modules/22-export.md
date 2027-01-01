# /export — produce a reproducible local build

Role perspective: `producer` (open `agents/producer.md` only for a specific gap). Confirm game root, target OS/architecture, engine, SDK, signing owner and intended store. Preserve project versions and locks. Resolve conflicting evidence before building. Use the installed skill's docs/VERSION-SUPPORT.md for source checks.

1. Export into a fresh versioned staging directory outside source and previous builds. Keep signing material, private configuration, logs, debug hooks and unrelated platform binaries out of the payload. Verify executable permissions, file case, redistributable dependencies and license notices.
2. Install in a clean location. Launch without editor caches, change settings, play, save, restart and reload. Check controller focus and audio. Test upgrading a disposable copy of a previous save. Record any untested device or failed check.
3. After signing and packaging, hash the immutable archive. For loose files record a sorted manifest of relative paths, sizes and SHA-256 digests. Report the revision, tool versions, target, artifact paths, checksums, commands without credentials and results in chat (record in `docs/EXPORT.md` when requested or archiving a release build). A changed payload requires fresh evidence.

## SteamPipe preparation

Map the AppID to the correct depot IDs using Steamworks. Separate shared data from Windows, Linux and macOS payloads where appropriate. Match OS restrictions, package entitlements, launch paths and executable flags. Compare each target's file list for accidental overlap or missing shared files.

For a local manifest preview, inspect the app VDF and every referenced depot VDF. Set ContentRoot to the staged files and BuildOutput outside them. Verify FileMapping, LocalPath, DepotPath, recursion and exclusions. Require Preview set to 1 and omit SetLive. A missing preview flag can cause an upload. Stop if unsure.

With an authorized account and an already authenticated SteamCMD session, the command inside SteamCMD is `run_app_build /absolute/path/to/preview.vdf`. Never embed credentials in scripts or reports. Review manifest and logs for every depot. Preview produces no playable Steam build. Leave uploads and branch changes to /release.

## itch.io preparation

Stage one clean directory per channel. For HTML5 check index.html at the upload root, relative asset paths under a subpath, focus recovery, touch and first-gesture audio. Confirm the page's browser-playable file settings. For desktop check each entry point and bundled libraries. Do not use a push as a dry run.

Return the artifact identity, evidence, unresolved Blocker and next testable action. Never upload or publish during export.
