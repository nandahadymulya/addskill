# Agent instructions

These instructions apply to work on the AddSkill repository. Do not copy them
into installed skills or use them as policy for another project.

Read [Constraints](CONSTRAINTS.md), [Security](SECURITY.md), and
[Contributing](CONTRIBUTING.md) before changing this repository.

Keep each skill self-contained. Put detailed guidance in optional files and
load only the references relevant to the task. Keep private data and project
policy out of this public repository. For work in a consuming repository, read
and follow that repository's instructions directly.

## Skill conventions

- Put each skill in `plugins/<domain>/skills/<skill-name>/SKILL.md`.
- Start the description with what the skill does, in third person. Follow it
  with when to use it. Add an exclusion when two tasks are easy to confuse.
- Write for execution: give concrete steps, decision points, and observable
  exit criteria. Use [Skill Anatomy](docs/skill-anatomy.md) for section guidance;
  its suggested headings are not mandatory.
- Check the catalog before adding a skill. Extend an existing skill rather than
  adding another with the same trigger and outcome. Keep its core workflow
  independent of other skills.
- Check the [validator policy](scripts/validation/skills.yml) for mechanical
  rules. Follow [Contributing](CONTRIBUTING.md#validate-skills) for checks.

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

## Dependency versions

When selecting or changing a dependency, action, runtime, or CLI version,
follow the [Version Audit skill](plugins/engineering/skills/version-audit/SKILL.md).
Verify the current pin and candidate against primary sources before proposing
an upgrade. Do not upgrade unrelated tools merely because a newer version exists.
