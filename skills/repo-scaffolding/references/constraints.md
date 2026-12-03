# CONSTRAINTS.md template

Keep explicit `MUST` and `MUST NOT` sections. Tie hard rules to an applicable
check or reviewer. Use `SHOULD` for preferences. Separate actual gates from
not-yet-enforced targets, and match release policy to the owner and repo.

~~~markdown
# Constraints for {{project-name}}

## Priority

A MUST is required. A MUST NOT is prohibited. A SHOULD is a default that
can be skipped with a stated reason. Do not weaken a gate to land a change.

## MUST

### Scope, Architecture, and Code

- Stay within the agreed paths and preserve unrelated changes.
- {{Document dependency direction, execution boundaries, and owned modules.}}

### Data, Security, and Reliability

- Validate untrusted inputs at the relevant boundary and handle failures.
- Preserve required notices and applicable security rules.

### Testing, Docs, and Git

- Add or update relevant tests for behavior changes. Run applicable gates.
- Update affected permanent docs in the same change.
- Follow the approved branch, review, and publication process.
- Stop the affected action when scope, approval, or a hard rule is unclear.

## MUST NOT

- Commit secrets, private data, or unredacted diagnostic evidence.
- Bypass required reviews, skip checks without approval, or weaken gates.
- Push, merge, deploy, change visibility, or rewrite shared history without
  the required authorization.
- Claim that an unwired control is enforced.

## Verification

| Gate | Pass condition | Verified command or reviewer | When |
| --- | --- | --- | --- |
| {{gate}} | {{threshold}} | {{command or reviewer}} | {{scope}} |

### Not Enforced Yet (Non-Blocking)

| Check | Current state | Next step |
| --- | --- | --- |
| {{check}} | {{what is missing}} | {{approved next action}} |

## Exceptions

None unless the governing policy allows an exception and the maintainer
records its scope, approver, reason, and expiry.
~~~

Omit the non-blocking table if there are no recorded targets. Do not leave
placeholder rules, commands, or thresholds in the generated file.
