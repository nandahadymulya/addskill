# SECURITY.md template

Use verified reporting routes and support commitments only. For a public repo,
publish only safe reporting instructions. Mention GitHub Private Vulnerability
Reporting only if enabled and confirmed. For a private repo, use the approved
internal channel without exposing contacts publicly. If none exists, say so;
do not invite disclosure in a public issue as a fallback.

~~~markdown
# Security Policy

## Provider and Host Terms

{{If applicable, document authorized accounts, provider boundaries, and data
or credential handling. Do not claim an integration grants extra permissions.}}

## Approval, Audit, and Recovery

{{Document the approvals, review evidence, and recovery or rollback process
that are actually in use for sensitive actions.}}

## Credentials and Project Data

Keep credentials out of source, fixtures, logs, and shared reports. Sanitize
diagnostic evidence before sharing. {{Add actual storage and trust boundaries.}}

## Vulnerability Reporting

{{List the verified private or internal route, or state that none is configured.}}
Do not post sensitive details publicly. Include affected version, impact, and
sanitized reproduction details. {{List supported versions only when confirmed.}}

## Verifying Security Changes

{{Name the applicable checks for access control, sensitive data, approvals,
or recovery, and link to the project's verified gates.}}
~~~

Delete inapplicable sections rather than presenting planned controls as live.
