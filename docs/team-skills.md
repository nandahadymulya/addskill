# Install skills from a team manifest

Keep reusable skills in their owning marketplace. A team's `plugin.json`
can select individual skills or whole domains without maintaining a copy
of the source. AddSkills is the display name of the public marketplace;
its ID remains `addskill`.

Under the existing manifest fields in `plugins/<domain>/plugin.json`, add:

```json
{
  "dependencies": [
    {
      "marketplace": "addskill",
      "version": "0.1.0",
      "skill": "second-brain",
      "expose": { "second-brain": "team-brain" }
    }
  ]
}
```

Use exactly one selector. `skill` selects one skill and its supporting
files. `domain` selects every skill in that domain. The version must match
the selected source's exact stable version. An `expose` map assigns
project-local names; `true` keeps the original names and makes the skills
user-invocable in Claude Code. With `false` or omitted, Claude Code hides
those imported skills from the user menu. Other clients do not get that
Claude-specific flag.

## Install interactively

From the project that will use the skills, give AddSkill a link to the
manifest file. Use an authenticated GitHub CLI for private links.

```sh
addskill '<GitHub plugin.json URL>'
addskill to claude '<GitHub plugin.json URL>'
```

The first form opens a client picker. Use the arrow keys to move, Space to
select one or more clients, and Enter to see the preview. The second form
skips the picker. Both ask **Yes / No** before writing; **No** is the
default. Press `y` to accept or Esc to cancel. When selected clients share
one skill directory, AddSkill installs there only once.

Use a build whose help lists the `LINK` argument. These forms are not in
v0.1.0 and require an interactive terminal.

## Use in automation

Run from the project that will use the skills. For a private GitHub link,
first sign in with GitHub CLI. Use a link to the manifest file, not to the
repository or to its README. Prefer a commit permalink for repeatable
installs.

```sh
addskill sync --client claude --manifest '<GitHub plugin.json URL>'
```

Review the selected skills, then repeat with `--apply`. You can also pass a
local manifest path. For testing a different local Git checkout of the
AddSkill catalog, pass `--source <path>`.

The binary fetches the published AddSkill tag named by the manifest and
creates only the selected skill directories. It does not need a Bun
installation, an AddSkill checkout, or a native client marketplace.
Git is required; GitHub URL input also requires authenticated `gh`.
It does not run bundled scripts or overwrite existing skills. Claude Code
recognizes the installed `SKILL.md`, not the AddSkill manifest.

This command is not in the v0.1.0 binary. GitHub URL input supports commit
permalinks and simple branch or tag names. Dependencies must currently
target the AddSkill marketplace. To use this command again with changed
selections, move the old imported skills aside first; existing folders are
never removed automatically.
