# Skill specification

Skillkit uses the [Agent Skills specification](https://agentskills.io/specification)
as its baseline. This page defines the narrower authoring profile for skills
maintained or distributed by Skillkit. Sending a skill to a project does not
send project rules or knowledge back to Skillkit.

## Skillkit profile

Each skill lives in its own directory with a `SKILL.md` entry point. The file
starts with YAML frontmatter, followed by the Markdown instructions.

- `name`: Required. A short lowercase name matching the directory, such as
  `my-skill`. Start with an ASCII letter. Use lowercase ASCII
  letters, digits, and single hyphens between name segments. Limit it to 64
  characters.
- `description`: Required. Nonempty, at most 1024 characters. Explain what
  the skill does and when to use it. Prefer a folded YAML scalar for
  multiline descriptions.
- `license`: Optional. Use a license identifier or name the bundled license file.
- `compatibility`: Optional. A nonempty string of at most 500 characters.
  Describe actual environment or tool requirements; omit if there are none.
  A requirements statement is not a list of tested clients.
- `metadata`: Optional. A string-to-string map. Record attribution in
  `author`. Keys such as `icon`, `logo`, and `logo-small` are display hints;
  client support varies.

Other fields allowed by the upstream spec may be valid in other projects but
are outside this authoring profile. See the [compatibility matrix](skills-compatibility.md)
and [validator rules](skills-validation.md).

```yaml
---
name: my-skill
description: >-
  Checks local JSON files for syntax errors. Use when asked to validate JSON
  or locate a parsing error.
compatibility: Requires Python 3.
metadata:
  author: nandahadymulya
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---
```

## Directory structure

In Skillkit, a package like `my-skill` lives under `plugins/<domain>/skills/my-skill/`.
Only `SKILL.md` is required by the Agent Skills format.

```text
my-skill/
├── SKILL.md          # Required: metadata + instructions
├── scripts/          # Optional: executable code
├── references/       # Optional: documentation
├── assets/           # Optional: templates, resources
└── ...               # Any additional files or directories
```

### Skillkit conventions

- A per-skill `README.md` can show the logo, purpose, and example prompt for
  people browsing the repository. Runtime instructions belong in `SKILL.md`.
- Put detailed guidance and reference examples in `references/`.
- Put executable helpers in `scripts/` only when they are needed.
- Put templates, images, and other reusable resources in `assets/`. Both
  `metadata.logo` and `metadata.logo-small` must resolve to bundled files when present.

Use paths relative to the skill directory for bundled resources. Keep
`SKILL.md` focused on the task, what it may change, and when to read a reference.
The client can discover the skill from its name and description, then load the
instructions and supporting files only as needed. See the
[client implementation guide](https://agentskills.io/client-implementation/adding-skills-support).

## Roles and permissions

A skill describes a workflow. An agent profile describes a role that can use
one or more skills. An `agents/` directory is not required by the skill format,
and profile discovery depends on the client. Skills do not grant
filesystem, network, publication, or approval permissions. Those remain with
the consuming project and its client.

## Reuse across repositories

Use the [Skillkit CLI](marketplace.md#install) to install a skill together
with its supporting files from a pinned commit. Record that commit in
the consuming repository and review updates through a pull request. Keep
project paths, credentials, and approval rules in the consuming project.
Do not edit vendored copies in place; propose shared changes upstream or
maintain a separately named local skill.

See [Contributing](../CONTRIBUTING.md) and [Constraints](../CONSTRAINTS.md).
