# Agent instructions

These instructions apply to work on the AddSkill repository. Do not copy them
into installed skills or use them as policy for another project.

[CLAUDE.md](CLAUDE.md) imports this file for Claude Code.

Read [Constraints](CONSTRAINTS.md), [Security](SECURITY.md), and
[Contributing](CONTRIBUTING.md) before changing this repository.

Keep each skill self-contained. Put detailed guidance in optional files and
load only the references relevant to the task. Keep private data and project
policy out of this public repository. For work in a consuming repository, read
and follow that repository's instructions directly.

## Task guides

Store local specs in `docs/specs/` and local plans and checklists in
`docs/tasks/`. Git ignores both directories.

- For skill changes, read [Skill Anatomy](docs/skill-anatomy.md) and the
  [validator policy](scripts/validation/skills.yml). Run the
  [skill checks](CONTRIBUTING.md#validate-skills).
- For Rust CLI changes, start with the
  [maintainer toolchain](cli/README.md#maintainer-toolchain), then read the
  relevant code in `cli/src/` and tests in `cli/tests/`.
- For marketplace or domain manifest changes, read the
  [manifest schemas](docs/plugin-framework.md#manifest-schemas).
- For release workflow changes, read the
  [release procedure and approval rules](docs/releasing.md#build-and-release)
  and the affected workflow under `.github/workflows/`.

Run the [repository checks](docs/authoring-cli.md#run-repository-checks) for
CLI, manifest, and release workflow changes.

For help installing AddSkill in another project, use the
[installation guide](docs/install.md).

## Skill conventions

- Put each skill in `plugins/<domain>/skills/<skill-name>/SKILL.md`.
- Start the description with what the skill does, in third person. Follow it
  with when to use it. Add an exclusion when two tasks are easy to confuse.
- Use the six exact level-2 headings in
  [Skill Anatomy](docs/skill-anatomy.md#required-section-structure), once each
  and in order. `bun run check:skills` fails when a skill breaks that structure.
- Give concrete steps, decision points, and observable exit criteria.
- Check the catalog before adding a skill. Extend an existing skill rather than
  adding another with the same trigger and outcome. Keep its core workflow
  independent of other skills.

## Writing conventions

Write documentation in plain, direct English. State the rule, decision, or
action first. Prefer concrete verbs and examples over generic introductions,
abstract claims, or repeated definitions. Use
[Addy Osmani's Skill Anatomy](https://github.com/addyosmani/agent-skills/blob/main/docs/skill-anatomy.md)
as a reference for clarity, not wording to copy. Keep skill validation
commands in [Contributing](CONTRIBUTING.md#validate-skills) and link to them
only where needed.

## Before submitting

Check changed Markdown and local links. For skill changes, run
[skill validation](CONTRIBUTING.md#validate-skills) and include both a matching
and a non-matching prompt. Report any checks you could not run. Do not
self-approve, merge, or release without maintainer authorization.

## Commit and PR attribution

Do not add a `Co-authored-by` or `Co-Authored-By` trailer to commit messages,
squash messages, or PR bodies. This applies regardless of the tool used.
Remove any trailer a tool adds before committing or submitting the PR. Leave
existing commits unchanged.

## Dependency versions

When selecting or changing a dependency, action, runtime, or CLI version,
follow the [Version Audit skill](plugins/engineering/skills/version-audit/SKILL.md).
Verify the current pin and candidate against primary sources before proposing
an upgrade. Do not upgrade unrelated tools merely because a newer version exists.
