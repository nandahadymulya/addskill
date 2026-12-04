# Agent instructions

Read [Constraints](CONSTRAINTS.md), [Security](SECURITY.md), and
[Contributing](CONTRIBUTING.md) before changing this repository. For any skill
change, follow the [skill anatomy](docs/skill-anatomy.md).

Keep each skill self-contained. Put detailed guidance in optional files and
load only the references relevant to the task. Keep private data and project
policy out of this public repository. For work in a consuming repository, read
and follow that repository's instructions directly.

Write documentation in plain, direct English. State the rule, decision, or
action first. Prefer concrete verbs and examples over generic introductions,
abstract claims, or repeated definitions. Use
[Addy Osmani's Skill Anatomy](https://github.com/addyosmani/agent-skills/blob/main/docs/skill-anatomy.md)
as a reference for clarity, not wording to copy. Keep skill validation
commands in [Contributing](CONTRIBUTING.md#validate-skills) and link to them
only where needed.

Check changed Markdown and local links. For skill changes, run
[skill validation](CONTRIBUTING.md#validate-skills) and include both a matching
and a non-matching prompt. Report any checks you could not run. Do not
self-approve, merge, or release without maintainer authorization.
