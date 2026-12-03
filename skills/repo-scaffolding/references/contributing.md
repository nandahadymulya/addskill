# CONTRIBUTING.md template

Use the same quality bar for humans and agents. Keep public instructions
contributor-facing only if the owner accepts external contributions. For a
private repo, use the approved internal tracker, access rules, and reviewers.
Do not claim that CI, branch protection, or a policy is enabled when it is not.

~~~markdown
# Contributing to {{project-name}}

{{How this project accepts changes and which policies apply.}}

## Read First

- Everyone: {{link to applicable constraints, conduct, and security files.}}
- Coding agents: read [AGENTS.md](AGENTS.md) before changes, if present.

## Humans

1. Use {{approved tracker or change process}} to define the target behavior.
2. Work from an up-to-date `{{base-branch}}` with a focused diff.
3. Run the applicable checks and submit the evidence for review.
4. Merge according to {{approved review and publication policy}}.

## Coding Agents

Follow the same workflow. State scope and verification before editing. Report
checks you could not run, preserve unrelated work, and do not self-approve,
publish, or bypass gates.

## Changing Core

{{Name the real boundaries, owners, and integration tests for core changes.}}

## Checks

{{Link to actual gates or name the exact commands and pass conditions.}}

## Provider and Host Terms

{{For projects that integrate providers, state account, quota, and credential
rules that contributors must respect.}}
~~~

Omit provider terms if no integration exists. Remove links to optional files
when absent. Do not add contribution-license terms without owner's approval.
