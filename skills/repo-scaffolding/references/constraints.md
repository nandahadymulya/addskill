# CONSTRAINTS.md template

Use `MUST` for a required action and `MUST NOT` for a prohibition. Each rule
needs a concrete check or a named human review. Distinguish enforced gates
from planned checks. Project-specific rules require the owner's agreement.

~~~markdown
# Repository constraints

## Priority

These constraints govern changes to this repository. If a request conflicts
with an enforced rule or authorization is unclear, stop the affected action
and ask the maintainer.

## MUST

- Run the checks required for the files changed. Report skipped checks and
  why they could not run.
- Preserve required license and attribution notices when adding or moving
  third-party material.
- [Add project-specific invariants the maintainer has approved.]

## MUST NOT

- Commit credentials, private data, or unredacted diagnostic logs.
- Publish, merge, deploy, change repository visibility, or rewrite shared
  history without the required authorization.
- Bypass a required review or weaken a failing gate to land a change.

## Verification

- [Name the command, CI gate, or human review for each applicable rule.]
- [List proposed checks separately; do not describe them as enforced.]

## Exceptions

Record any deviation the governing policy permits and the maintainer
approves. Include its scope, approver, expiry if applicable, and follow-up.
~~~

Replace or remove bracketed instructions before committing. Repository
constraints document the rules; the configured checks and access controls
enforce them.
