# AddSkill marketplace

The AddSkill CLI reads the [marketplace manifest](../marketplace.json)
to find installable domains. Each domain's `plugin.json` describes that
domain and its version. These are the source manifests; there are no separate
marketplace manifests for individual clients.

Pick one domain or one skill:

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
use the full SHA of a reviewed AddSkill commit. Install needs Git; the
project does not need a AddSkill checkout.

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
addskill install second-brain --client codex --rev "$rev"
addskill install domain engineering --client claude --rev "$rev"
```

The CLI fetches only the pinned revision from the public AddSkill source.
See [client targets](clients.md) for the project paths and shared folders.
The whole skill directory travels together. The installer does not execute
bundled scripts or require Bun, pnpm, or Ruby.

A domain installs its skills as individual packages. The CLI does not
register a native marketplace or install hooks or agents. Remote team
marketplaces are not supported yet.
For a local smoke test, pass `--source /path/to/addskill` and a full commit
SHA from that repository; working tree edits are not installed.

## Upgrade

The CLI refuses to replace any existing skill directory. Review the old
and new revisions, then move the affected skill directories out of the
client's skill search path and run install again with the new SHA. The
same rule applies to files you have edited locally.
