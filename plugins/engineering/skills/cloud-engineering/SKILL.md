---
name: cloud-engineering
description: >-
  Plans and reviews infrastructure-as-code changes. Use for Terraform
  resource changes or environment configuration. Do not use for routine
  application changes or to infer infrastructure from a project name.
metadata:
  author: nandahadymulya
---

# Cloud Engineering

## Overview

Plan an infrastructure change with known ownership, scope, and rollout risks.

## When to Use

- Plan or review Terraform resources or environment configuration.
- Route routine application changes to the application repo. Establish infrastructure ownership from configuration.

## Core Process

1. Locate the configuration and state owner for the resource. Record the
   environment, state boundary, intended principal, and consumers. If
   ownership, environment, or authorization is unresolved, ask, and do not
   create a second definition.
2. Separate planned creation, update, replacement, and deletion. Pay
   particular attention to shared identities, secrets, and persistent data.
   Keep credentials out of configuration, fixtures, and reports.
3. Run the repository's local formatting and validation checks. Review a
   plan only in the intended environment with authorized access. Tie each
   proposed action to a redacted plan or other available evidence, and
   surface replacements, deletions, and rollback limits.
4. Report formatting, local validation, and environment-specific plan review
   separately. Without state, credentials, or a current plan, name the claims
   that remain unverified and the owner's next steps. For example:
   "Formatting and config validation passed. No current production plan, so
   replacement and deletion impact is unverified."
5. Keep apply and state edits within their authorized workflow.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| The resource looks absent, so add a second definition. | Identify the configuration and state owner before planning creation. |
| Format and validate passed, so the rollout is safe. | Neither shows what will change in the target environment. |

## Red Flags

- A shared identity, secret, or persistent resource is replaced without identifying consumers.

## Verification

- [ ] Report formatting, local validation, and plan review separately, with the evidence for each planned action.
- [ ] Report the blast radius, sequence, rollback limits, and unverified items. Redact sensitive values.
