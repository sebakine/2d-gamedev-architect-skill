# /start

Role perspective: `producer` (open `agents/producer.md` only for a specific gap).

Inspect project markers and existing docs before setup. Confirm engine and root. For an idea alone, start with /pitch. Only initialize when the user wants a workspace and has chosen the engine. Explain that setup creates planning files and folders, not a runnable game. Use `gda init --engine ENGINE --root "GAME_PATH"` if the installed CLI offers init. Otherwise use `python scripts/init_project.py --engine ENGINE --root "GAME_PATH"` from the skill directory with an absolute game path. Replace ENGINE with godot, unity, web (Phaser or KAPLAY) or bevy. On conflict, inspect the selected game folder before retrying. Never switch installers to bypass a refusal. Verify state and give one concrete next action.

Report evidence and remaining risk. Keep unresolved work in Blocker and set Next to a testable action.
