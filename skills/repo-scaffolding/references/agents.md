# AGENTS.md template

Keep the instructions operational: where to work, what cannot change, and
what counts as evidence. Adapt rule order to the project. Link only to files
that exist and omit optional sections or bullets that do not apply.

~~~markdown
# AGENTS.md

## 1. Role and Precedence

- Work as a coding agent in {{project-name}}, within the requested scope.
- Follow [Constraints](CONSTRAINTS.md) first, then the approved contribution
  workflow, this file, and technical documentation.
- Do not grant yourself approval or act outside the project's permissions.

## 2. Read First

- Read [Constraints](CONSTRAINTS.md) before changing files.
- Read [Contributing](CONTRIBUTING.md) for branch and review rules, if present.
- {{Name the existing architecture, product, or surface docs to read for a
  particular kind of change.}}

## 3. Architecture and Execution Invariants

- {{Describe dependency direction, owned modules, and execution boundaries.}}
- {{Identify permission checks, data ownership, or one-way state transitions
  that must remain intact. Omit rules that do not exist.}}

## 4. Agent Workflow

1. State the target behavior, scope, and verification plan.
2. Make the smallest focused change and add behavior tests where applicable.
3. Run applicable gates in [Constraints](CONSTRAINTS.md). Report skipped or
   unavailable checks with reasons.
4. Update affected docs and hand off the diff, evidence, and open risks.

## 5. Git, Branch, and Docs Rules

- {{Use the approved base branch, branch names, and merge or push workflow.}}
- Preserve unrelated work. Do not bypass checks or publish without approval.
- Update the relevant permanent docs when behavior, interfaces, or inputs change.

## 6. Skills and Code Hygiene

- Use only verified project skills. They do not expand tool permissions.
- Follow existing patterns; keep comments for non-obvious reasons or invariants.
~~~
