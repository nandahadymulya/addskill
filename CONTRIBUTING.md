# Contributing

Open a pull request for a new skill or a change to a shared workflow. Read the
[skill specification](docs/skills-spec.md) and [constraints](CONSTRAINTS.md)
first.

- Explain the task, the intended trigger, and what the skill must leave alone.
- Include one matching prompt and one nearby prompt that should not trigger it.
- Link supporting files only when the workflow needs them. Check all bundled
  paths from a copy of the skill directory.
- Run `ruby scripts/validate-skills.rb` and review any warnings. See the
  [validator rules](docs/skills-validation.md).
- Use synthetic or explicitly public evidence in examples and fixtures.
- State what you tested and any client-specific behavior you could not verify.

Keep reusable changes here and project policy in the consuming repository.
Submit changes for maintainer review; passing checks does not authorize merging.

For changes that affect users, follow the [release guide](docs/releasing.md)
and include a Changeset. Do not publish from a feature branch.

The [authoring CLI](docs/authoring-cli.md) wraps the same validator and
marketplace generator for local development.
