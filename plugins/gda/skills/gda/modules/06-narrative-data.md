# /narrative — author validated data

Keep a lore card per fact in docs/LORE.md with stable ID, source, reveal condition and conflicting claims. Example grid.failure is a blackout revealed on room entry by a dim beacon. Main quests gate completion. Side quests may enrich the fact but must never unlock mandatory exits. Defer optional content beyond the slice.

Author UTF-8 data/dialogues.json at project root. The loader selects locale then falls back to en. A null next closes the conversation.

Schema for data/dialogues.json: top-level integer `version` (`1`) and array `nodes`, where each node holds `id` (unique string), `speaker` (string), `text` (locale map such as `en` and `es`), and `next` (target node ID or `null` to end). Example chain: `gate` (`keeper`) -> `hint` (`keeper`) -> `null`; separate side node `bell` -> `null`.

Parse data/quests.csv with a CSV reader. Empty `requires` means available at start:

| id | kind | requires | dialogue | event | count | reward |
|---|---|---|---|---|---:|---:|
| restore | main | | gate | FuseInserted | 1 | 10 |
| signal | side | restore | bell | BellRung | 1 | 2 |

Validate version, unique IDs, known speakers and event registry, existing links, terminating dialogue chains, acyclic prerequisites, positive integer counts and nonnegative integer rewards. Reject a main quest with any transitive side dependency. Report file and offending ID before packaging.

Import validated records as read-only engine resources or copy them into the Web build. Runtime tracks only quest ID, status and progress. On matching events increment active progress up to count. Persist completion and reward together once, then publish QuestCompleted. Save stable IDs and schema version. Test duplicate delivery, reload, missing translations, broken links and main-only completion. Record validated schema version in Next.
