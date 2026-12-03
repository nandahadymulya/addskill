# Skillkit marketplace

Skillkit installs skills through its CLI, `addskill`. Each domain can be installed
independently. Pick one domain or one skill:

| Domain | Skills |
| --- | --- |
| `audio` | Sound engineering |
| `career` | Job application, job search, resume |
| `design` | Design engineering, visual design |
| `documentation` | Technical writing |
| `engineering` | CI/CD, cloud and code, GitHub workflow, testing |
| `knowledge` | Second Brain |
| `tooling` | Repository scaffolding, skill authoring |

## Install

First [install the CLI](../README.md#get-started). From your project's root,
use the full SHA of a reviewed Skillkit commit. Install needs Git; the
project does not need a Skillkit checkout.

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
addskill install second-brain --client codex --rev "$rev"
addskill install domain engineering --client claude --rev "$rev"
```

The CLI fetches only the pinned revision from the public Skillkit source.
The Codex adapter writes under
`.agents/skills/`; the Claude Code adapter writes under `.claude/skills/`.
The whole skill directory travels together. The installer does not execute
bundled scripts or require Node.js or Ruby.

A domain installs its skills as individual packages. The CLI does not
register a native marketplace or install hooks or agents. Other clients
and organization-specific remote marketplaces are not supported yet.
For a local smoke test, pass `--source /path/to/skillkit` and a full commit
SHA from that repository; working tree edits are not installed.

## Upgrade

The CLI refuses to replace any existing skill directory. Review the old
and new revisions, then move the affected skill directories out of the
client's skill search path and run install again with the new SHA. The
same rule applies to files you have edited locally.

If you installed the old Skillkit marketplace in the client, remove or
disable its old plugins before installing the same skills with the CLI.
Otherwise the client can discover two copies.
