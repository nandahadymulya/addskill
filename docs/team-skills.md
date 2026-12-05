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

## Manifest rules

`sync` checks the whole manifest before it fetches anything and lists every
problem it can find there:

- `$schema` is `../../schemas/v1/plugin.schema.json`, and `name` is a valid name.
- The file is at most 64 KiB and declares 1 to 64 dependencies.
- Each dependency names the `addskill` marketplace, an exact `version`, and
  exactly one `skill` or `domain`. Domain names have at most 55 characters.
- Skill names and aliases are lowercase slugs that are not Windows device names.
- An alias for a `skill` dependency names that skill, and no two dependencies
  claim the same name.

Aliases for a domain's skills, other name clashes involving a domain, and the
total size are checked after fetching.

`sync` ignores `version`, `description`, `author`, `license`, and other
top-level fields. The [plugin schema](../schemas/v1/plugin.schema.json) requires
the first four and rejects unknown fields, because it also describes AddSkill's
own domains. It also cannot express some of the rules above. The
[shared examples](../tests/fixtures/team-manifests/index.json) list where the
two differ.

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

These forms require AddSkill v0.2.0 or later and an interactive terminal.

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
creates only the selected skill directories. Each one gets the repository's
license under `licenses/addskill/` and an `.addskill.json` install record. The
command does not need a Bun installation, an AddSkill checkout, or a native
client marketplace.
Git is required; GitHub URL input also requires authenticated `gh`.
It does not run bundled scripts or overwrite existing skills. Claude Code
recognizes the installed `SKILL.md`, not the AddSkill manifest.

This command requires v0.2.0 or later. GitHub URL input supports commit
permalinks and simple branch or tag names. Dependencies must currently
target the AddSkill marketplace. To use this command again with changed
selections, move the old imported skills aside first; existing folders are
never removed automatically.

## Update a synced skill

Use `update` with the installed directory name, which is the alias if
`expose` assigned one. Preview first, then repeat with `--apply`:

```sh
addskill update team-brain --client claude --tag vX.Y.Z
addskill update team-brain --client claude --tag vX.Y.Z --apply
```

The install record keeps the upstream name and the Claude Code
`user-invocable` setting, so the update preserves the alias and that setting.
If you synced from a local repository, pass the same `--source` again.

`update` changes the installed skill, not your manifest. After updating, set the dependency's `version` in
`plugin.json` so that a later `sync` selects the same release. To change a
selector, alias, or `expose` value, move the skill aside and sync again.

Skills synced by AddSkill v0.3.0 or earlier have no install record and cannot
be updated, even with `--from-tag`. Move them out of the skills directory and
sync again.
