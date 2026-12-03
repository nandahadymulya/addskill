# Skillkit marketplace

The marketplace ID is `skillkit`. Each plugin is independently installable.
Pick the domain you need:

| Plugin | Skills |
| --- | --- |
| `skillkit-audio` | Sound engineering |
| `skillkit-career` | Job application, job search, resume |
| `skillkit-design` | Design engineering, visual design |
| `skillkit-documentation` | Technical writing |
| `skillkit-engineering` | CI/CD, cloud and code, GitHub workflow, testing |
| `skillkit-knowledge` | Second Brain |
| `skillkit-tooling` | Repository scaffolding, skill authoring |

The domain plugins replace the unreleased `skillkit-core` bundle. Remove the
old bundle before installing the new plugins to avoid loading skills twice.
A previously pinned copy is unchanged; update its source path when adopting
a newer revision. All domains share one release version.

## Claude Code

In Claude Code, add the repository marketplace, then install a domain:

```text
/plugin marketplace add nandahadymulya/skillkit
/plugin install skillkit-knowledge@skillkit
```

The marketplace entry supplies plugin metadata. Claude finds skills in the
plugin's default `skills/` directory.

## Codex

```sh
codex plugin marketplace add nandahadymulya/skillkit
```

Select the Skillkit marketplace in the Plugins Directory and install the
domain you need. Codex uses its own marketplace catalog to locate the domain's
portable manifest.

## Install one skill

Use the [Skills CLI](https://github.com/vercel-labs/skills) instead of a domain
plugin if you want only one skill. From the consuming project:

```sh
npx skills add nandahadymulya/skillkit --skill second-brain -a codex
```

Do not also install the domain in that client if it would expose the same
skill twice.

## Other clients

Use the [manual skill install](../README.md#get-started) if your client reads
`SKILL.md` directly. This repository does not ship native marketplace or
extension adapters for other clients yet.

See [Claude Code marketplace docs](https://code.claude.com/docs/en/plugins/create-marketplace),
[Codex plugin packaging](https://developers.openai.com/plugins/build/plugins),
and the [adapter framework](plugin-framework.md).
