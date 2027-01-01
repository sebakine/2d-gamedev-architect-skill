# Install GameDev Architect in a game project

[English overview](../README.md) · [Inicio en español](../README.es.md) · [Release files and checksums](https://github.com/sebakine/2d-gamedev-architect-skill/releases/tag/v1.5.0)

Choose **one** method. Open the game root in your agent, then start a fresh session. The ZIP and installer use different skill names. A route such as `/doctor` is an instruction passed to the skill. It may not appear as a standalone editor command.

## Standalone ZIP

Download [gda-skills-standalone.zip](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/gda-skills-standalone.zip). Compare its SHA-256 with the matching line in [SHA256SUMS.txt](https://github.com/sebakine/2d-gamedev-architect-skill/releases/download/v1.5.0/SHA256SUMS.txt). Use `Get-FileHash gda-skills-standalone.zip` in PowerShell or `shasum -a 256 gda-skills-standalone.zip` on macOS.

Unpack into a temporary folder. Copy the `gda` folder and all 12 `gda-*` folders side by side into the destination below. Avoid an extra ZIP wrapper directory. Keep existing unrelated skills. Each specialist needs its sibling `../gda/SKILL.md`.

| Agent | Project destination | Try in the agent chat |
|---|---|---|
| [Claude Code](https://code.claude.com/docs/en/skills) | `.claude/skills/` | `/gda /pitch Compare two ways to introduce wall jumps.` |
| [Codex](https://developers.openai.com/codex/skills/) | `.agents/skills/` | `$gda /doctor Check the engine and state without writing files.` |
| [Antigravity](https://antigravity.google/docs/skills/) | `.agents/skills/` | `Use GDA /plan to fit this level into two weekends.` |
| [Cursor](https://cursor.com/docs/context/skills) | `.cursor/skills/` | `Use GDA /debug. One pickup scores twice after a restart.` |
| Windsurf | `.windsurf/skills/` | `Use GDA /resume. Read my saved decisions.` |
| [Gemini CLI](https://geminicli.com/docs/cli/using-agent-skills/) | `.gemini/skills/` | Run `/skills list` in a trusted workspace, then [try the rooftop game](https://sebakine.github.io/2d-gamedev-architect-skill/gemini-cli/). |

Codex and Antigravity share a folder. If your host already discovers a shared installation, skip the second copy. When a shortcut is unavailable, select the skill or point the agent to the actual SKILL.md. For plugin archives see [plugin layouts](plugins.md).

## Portable CLI installer

Choose the executable for Windows (`x86_64`), Linux (`x86_64`), macOS Intel (`x86_64`), or Apple Silicon (`aarch64`). Extract it and put its directory on PATH. For a source build run `cargo install --path . --locked` from the repository. From your **game root** run the matching install command, replacing `cursor` with `claude`, `codex`, `antigravity` or `windsurf` as appropriate.

```sh
gda install --host cursor --root .
gda hosts --root .
gda next .
```

This creates a single `2d-gamedev-architect-skill/SKILL.md` under the selected destination. Ask the agent to use that name. The CLI includes all supporting files and role profiles. The optional `gda mcp config --host cursor` prints configuration for a local server. It does not enable it automatically.

## skills.sh

With Node and npm, run `npx skills add sebakine/2d-gamedev-architect-skill --skill 2d-gamedev-architect-skill`. It copies only the self-contained `skills/2d-gamedev-architect-skill` folder, without source, tests or artwork. Keep `--skill`: `--list` also shows `gda`, the copy packaged for the Claude plugin, and installing both would load duplicate instructions.

### Compact ZIP

For a new project, choose **one** source. The GitHub command above remains the default. This alternative tracks the latest Pages build of `main` and installs the same skill name from a different URL. Keep your existing installation if you already use GitHub.

```sh
npx skills@1.13.1 add https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip --copy
```

Choose your agent when prompted. The [compact ZIP](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip) contains one skill with its roles, modules, license and notices. For manual installation, compare the download with its [SHA-256](https://sebakine.github.io/2d-gamedev-architect-skill/2d-gamedev-architect-skill.zip.sha256) and extract the single folder into your agent's skills directory. Use the tagged standalone bundle below for a fixed release or separately selectable specialists.

### Standalone release

For a compact skills.sh copy from the verified ZIP, run the following from the game folder. Replace the path with the extracted standalone ZIP's **gda subfolder**. This installs just the main skill with its bundled roles. To expose the twelve separately selectable specialists, use the complete ZIP instead.

```sh
npx skills@1.13.1 add "../unpacked/gda" --agent codex --copy -y
```

Agent IDs include `claude-code`, `codex`, `antigravity` and `cursor`. Version 1.13.1 uses `.agents/skills/` for Cursor in this mode. The GDA CLI uses `.cursor/skills/`. Check for an existing copy first. The automated tests exercise local folder discovery, file contents, repeat installation and removal. They do not certify editor activation or remote catalog rankings.

## Update or remove

Use the same method and host you originally chose. For CLI installations, install the desired executable first. Run `gda update --host cursor --root . --dry-run` and review before repeating without the preview flag. Use `gda uninstall --host cursor --root .` for removal. The CLI moves replaced copies into `.gda-backups/`. For manual copies, back up the old GDA folders outside discovery paths and compare local changes before replacing them. Preserve the game's own docs and saves.
