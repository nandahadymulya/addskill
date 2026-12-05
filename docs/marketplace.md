# AddSkill marketplace

The AddSkill CLI reads the [marketplace manifest](../marketplace.json)
to find installable domains. Each domain's `plugin.json` describes that
domain and its version. These are the source manifests; there are no separate
marketplace manifests for individual clients. Catalog entries use a local
plugin path; see the [manifest format](plugin-framework.md).

Pick one domain or one skill:

| Domain | Skills |
| --- | --- |
| `audio` | Sound engineering |
| `career` | Job application, job search, resume |
| `design` | Design engineering, visual design |
| `documentation` | Technical writing |
| `engineering` | Agent engineering, CI/CD and automation, cloud engineering, code engineering, Git workflow and versioning, GitHub workflow, testing, version audit |
| `knowledge` | Second Brain |
| `tooling` | Repository scaffolding, skill authoring |

## Install

[Install the CLI](install.md) and run it from your project root. Git is
required; an AddSkill checkout is not. If `addskill install --help` lists
`--tag`, install from a reviewed release tag:

```sh
addskill install second-brain --client codex --tag v0.1.0
addskill install domain engineering --client claude --tag v0.1.0
```

The CLI resolves the tag to a commit and writes it to `.addskill.json` inside
each installed skill. It also copies the repository's license to
`licenses/addskill/` in each skill. Branch names and prerelease tags are not accepted.
Use `--rev <full-commit-sha>` instead for an exact commit, or if you have the
v0.1.0 binary, which does not have `--tag` or `update`.

See [client targets](clients.md) for project paths and shared folders.
AddSkill does not execute bundled scripts, overwrite an installed skill
during install, or require Bun. A domain installs individual skill packages;
it does not register a client marketplace or install hooks or agents.
For a local Git repository, pass `--source /path/to/addskill`; working tree
edits are not installed.

## Update one skill

If `addskill update --help` is available, replace `vX.Y.Z` with your target
release tag. Run once to preview and repeat with `--apply` after reviewing:

```sh
addskill update second-brain --client codex --tag vX.Y.Z
addskill update second-brain --client codex --tag vX.Y.Z --apply
```

The preview shows the old and new commits and which files change. Updates
are never automatic and refuse to replace local edits, extra files, missing
files, or symlinks. To update a domain's skills, update each skill separately.
For a managed local install, pass the original `--source` again. For skills
installed from a team manifest, see
[Update a synced skill](team-skills.md#update-a-synced-skill).

An install made by AddSkill v0.3.0 or earlier gains the license files on its
next update to a newer commit. Those older binaries cannot update a skill that a
newer binary installed or updated; they report an unsupported pin version.

For an older install without a saved pin, add `--from-tag v0.1.0` if that
tag matches the version you installed. AddSkill checks the existing files
before adopting them. This does not work for a skill that contains
`licenses/addskill/` without a pin, such as one synced by an older binary. If
you do not know the previous tag, move the old skill outside the client's skill
directory before reinstalling, and keep your original files.

This updates the skill, not the binary. See [Install AddSkill](install.md)
for the binary.
