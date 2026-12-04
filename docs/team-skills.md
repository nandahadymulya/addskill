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

From the consuming project, using a tested AddSkill authoring build:

```sh
addskill sync --client claude --manifest plugins/team/plugin.json \
  --toolchain ../addskill-tools --catalog ../addskill-v0.1.0
```

Review the preview, then repeat with `--apply`. AddSkill creates only
the selected project-local skill directories. It does not install a
marketplace, run bundled scripts, or overwrite an existing skill. Claude
Code recognizes the installed `SKILL.md`, not the AddSkill manifest.

This authoring command needs Bun and a trusted AddSkill toolchain checkout
with its dependencies installed. Supply each source as a reviewed local
checkout with `--catalog`; the command does not fetch remote or private
sources. The v0.1.0 binary does not include `sync`. A link-only bootstrap
that fetches and runs these steps is not included.
