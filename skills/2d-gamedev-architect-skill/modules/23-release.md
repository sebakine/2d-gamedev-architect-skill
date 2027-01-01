# /release — review a specific build

Role perspective: `producer` (open `agents/producer.md` or `templates/RELEASE_TEMPLATE.md` only for specific gaps). Match QA, security, rights, save recovery, accessibility, performance and signing evidence to the exact export hash or file manifest. Hold if evidence is missing, a blocker remains or the payload changed. Record a rollback owner, previous known-good build and save compatibility before distribution.

Use the installed skill's docs/VERSION-SUPPORT.md to recheck current platform rules. Draft notes and a decision first. Never infer permission from an earlier build, login or successful test. Obtain explicit authorization for the exact payload, account, destination, audience and action before upload, branch promotion, survey submission, publication or rollback. Keep credentials out of chat and logs.

## Steam

- Inventory player-facing content made with generative AI during development separately from content generated while playing. For the Content Survey record what ships, how it was produced, rights and review evidence. For live generation also document safeguards against illegal output, tests, failure handling and any service dependency. Distinguish tooling used only for development from content players consume. Escalate uncertainty to the owner before submission.
- For Steam Deck, test controller-only navigation from launch through exit, matching glyphs, text entry and on-screen keyboard, default performance, suspend/resume and save recovery. Inspect clipping at 1280×800 and 1280×720. Check character height at 1280×800 against the current 9 px minimum. Record hardware, settings and evidence. Local checks cannot grant a Valve rating.
- Review the /export preview and ensure the upload VDF differs only as intended. For an authorized upload omit Preview and SetLive, use the authenticated SteamCMD session and run `run_app_build /absolute/path/to/upload.vdf`. Record BuildID and depot manifests. With branch approval assign to a restricted beta and verify a fresh install and update through Steam. Publishing to the default branch is a separate decision. Retain the prior BuildID for rollback.

## itch.io

Check page visibility and the exact account, slug and existing channel. A push can immediately change what players download. After upload approval only, substitute the approved values in `butler push STAGED_DIR OWNER/GAME:CHANNEL --userversion VERSION`. Keep channels stable across updates (for example windows, linux, osx or html5). Verify processing, platform labels, download or browser launch and upgrade from the last build. Capture channel, version and build identifier. Keep the prior payload for an authorized recovery.

Report the last completed step, evidence, remaining Blocker and Next. Never describe an upload as a verified public release without checking distribution.
