# AddSkill client targets

Use `--client` to choose the project skill directory. AddSkill installs the
same `SKILL.md` package and its bundled files for every target. It does not
translate skills into rules or register a native marketplace.

| Flag | Client surface | Project directory |
| --- | --- | --- |
| `codex` | [Codex](https://developers.openai.com/api/reference/cli) | `.agents/skills/` |
| `claude` | [Claude Code](https://code.claude.com/docs/en/skills) | `.claude/skills/` |
| `gemini` | [Gemini CLI](https://geminicli.com/docs/cli/using-agent-skills/) | `.agents/skills/` |
| `cursor` | [Cursor / Grok Build Agents Window](https://docs.grok.com/build/agents-window/skills) | `.agents/skills/` |
| `grok` | [Grok Build Terminal UI](https://docs.grok.com/build/features/skills-plugins-marketplaces) | `.grok/skills/` |
| `antigravity` | [Antigravity App, CLI, and IDE](https://antigravity.google/docs/skills) | `.agents/skills/` |

## Shared folders

Install once for clients that read the same project path. For example, a
skill installed with `--client codex` is already in the documented project
location for current Gemini CLI, Grok Build Agents Window, and Antigravity.
Running install again for one of those targets does not overwrite the
existing directory. Older clients may not read the shared alias.

Grok Build Terminal UI uses a separate project path from the Agents Window.
Use `--client grok` for that surface.

## Scope and verification

AddSkill writes project-local files. It does not install into ChatGPT or
Claude web apps, sync to cloud agents, modify client settings, or grant
permissions. Gemini CLI requires a trusted workspace to load project skills.

Installer tests verify destination paths and bundled files for every
target. To verify discovery in your client version, open the project and
look for the installed name in its skills panel or skill list.

See the [CLI cheatsheet](cli-cheatsheet.md) for installation commands.
