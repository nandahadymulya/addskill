# Skill specification

Skillkit uses the [Agent Skills specification](https://agentskills.io/specification)
as its baseline. This page defines the narrower authoring profile for skills
maintained or distributed by Skillkit. Sending a skill to a project does not
send project rules or knowledge back to Skillkit.

## Skillkit profile

Each skill lives in its own directory with a `SKILL.md` entry point. The file
starts with YAML frontmatter, followed by the Markdown instructions.

- `name`: Required. One lowercase word matching the directory, such as
  `ingest`. Use ASCII letters and digits, start with a letter, and use at
  most 64 characters.
- `description`: Required. Nonempty, at most 1024 characters. Explain what
  the skill does and when to use it. Prefer a folded YAML scalar for
  multiline descriptions.
- `metadata`: Optional. A string-to-string map. Keys such as `icon` and
  `logo` are display hints; client support varies.

Other fields allowed by the upstream spec may be valid in other projects but
are outside this authoring profile. The one-word naming rule is also local
to Skillkit; the upstream format allows hyphenated names.

```yaml
---
name: ingest
description: >-
  Records authorized source material with provenance. Use when asked
  to capture evidence without editing the wiki.
metadata:
  icon: inbox
  logo: assets/logo.svg
---
```

## Optional files

```text
skills/ingest/
├── SKILL.md
├── references/source.md
└── assets/logo.svg
```

- Put templates, examples, and detailed guidance in `references/`.
- Put executable helpers in `scripts/` only when they are needed.
- Put images or other reusable assets in `assets/`. A `metadata.logo` path
  must resolve inside the skill directory to a bundled file.

Use paths relative to the skill directory for bundled resources. Keep
`SKILL.md` focused on the task, what it may change, and when to read a reference.
The client can discover the skill from its name and description, then load the
instructions and supporting files only as needed. See the
[client implementation guide](https://agentskills.io/client-implementation/adding-skills-support).

## Roles and permissions

A skill is a workflow. A profile such as `curator` is a role that can use a
skill such as `compile`. An `agents/` directory is not required by the skill
format, and profile discovery depends on the client. Skills do not grant
filesystem, network, publication, or approval permissions. Those remain with
the consuming project and its client.

## Reuse across repositories

Copy selected skill directories with their supporting files from a pinned
Skillkit commit. Record the source commit in the consuming repository and
review updates through a pull request. Keep project paths, credentials, and
approval rules in the consuming project. Do not edit vendored copies in place;
propose common changes upstream or maintain a separately named local skill.

See [Contributing](../CONTRIBUTING.md) and [Constraints](../CONSTRAINTS.md).
