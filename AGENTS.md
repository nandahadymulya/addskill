# Agent instructions

Read [Constraints](CONSTRAINTS.md), [Security](SECURITY.md), and
[Contributing](CONTRIBUTING.md) before changing this repository. For any skill
change, follow the [skill specification](docs/skills-spec.md).

Keep each skill self-contained. Put detailed guidance in optional files and
load only the references relevant to the task. Keep private data and project
policy out of this public repository. For work in a consuming repository, read
and follow that repository's instructions directly.

Check changed Markdown and local links. For skill changes, verify the frontmatter
and bundled paths and include both a matching and a non-matching prompt. Report
any checks you could not run. Do not self-approve, merge, or release without
maintainer authorization.

When selecting or changing a dependency, action, runtime, or CLI version,
follow the [Version Audit skill](plugins/engineering/skills/version-audit/SKILL.md).
Verify the current pin and candidate against primary sources before proposing
an upgrade. Do not upgrade unrelated tools merely because a newer version exists.
