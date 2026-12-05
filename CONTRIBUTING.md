# Contributing to AddSkill

Use the [issue forms](https://github.com/nandahadymulya/addskills/issues/new/choose)
to report a bug or propose a change. Report sensitive findings using the
[security policy](SECURITY.md), not a public issue.

Open a pull request for a new skill or a change to a shared workflow. Read the
[skill anatomy](docs/skill-anatomy.md) and [constraints](CONSTRAINTS.md)
first. Set up the [maintainer tools](cli/README.md#maintainer-toolchain) before
you run the local checks.

- Explain the task, the intended trigger, and what the skill must leave alone.
- Include one matching prompt and one nearby prompt that should not trigger it.
- Link supporting files only when the workflow needs them. Check all bundled
  paths from a copy of the skill directory.
- Run the [repository checks](docs/authoring-cli.md#run-repository-checks)
  and review any warnings. For skills, see [Validate skills](#validate-skills).
- Use synthetic or explicitly public evidence in examples and fixtures.
- State what you tested and any client-specific behavior you could not verify.

Keep reusable changes here and project policy in the consuming repository.
Submit changes for maintainer review; passing checks does not authorize merging.

## Change and release workflow

Name contributor branches `<type>/<topic>` and separate words in the topic
with hyphens. Use `feat/`, `fix/`, `hotfix/`, or `chore/`, such as
`feat/team-skill-manifests`, `fix/release-workflow-chain`,
`hotfix/installer-checksum`, or `chore/pre-release-cleanup`. Docs, refactor,
and CI work use `chore/` on the branch. The commit type can still be `docs:`,
`refactor:`, or `ci:`. See [Branching](docs/branching.md) for the base branch,
the merge target, and when to use `hotfix/`.

1. Open a PR against the branch you started from. For work on the active line,
   that branch is `main`. Include a Changeset for user-facing changes, such as
   a new skill or CLI behavior. Internal-only changes and typo fixes do not
   need a version bump.
2. On `main`, after the PR merges, Changesets opens or updates a version PR if
   changesets are pending. Leave that PR open to defer release.
3. Before merging the version PR, wait for its checks. If GitHub asks to run
   checks on the bot PR, approve the workflows. That is not publish approval.
4. Merging the version PR starts release preparation. A maintainer reviews and
   approves the final publish job in the protected `github-release` environment.

See [Releasing](docs/releasing.md) for the version, build, and recovery steps.
Do not publish from a feature branch.

## Validate skills

From the repository root, run `bun run check:skills`. To validate one skill,
pass its directory or `SKILL.md` path. If you change the validator or its
[policy](scripts/validation/skills.yml), run `bun run test:skills` as well.

Missing, renamed, duplicate, extra, or out-of-order level-2 headings fail
validation. Use the [required section structure](docs/skill-anatomy.md#required-section-structure).
Review warnings and verify that references support
their claims; the validator cannot check that for you.

## Local Git checks

Git normalizes tracked text to LF. To opt into the lightweight pre-commit
whitespace check for this checkout, run:

```sh
git config --local core.hooksPath .githooks
```

If you already use custom hooks, keep that setup and run
`git diff --cached --check` yourself. CI runs regardless of local hooks.
Docs-only changes such as README or user guides get a whitespace check
without building the CLI. Changes to skill Markdown still run the full checks.

The [authoring CLI](docs/authoring-cli.md) provides one command, which CI also
runs, to check installability, manifests, and skills in a trusted checkout.
