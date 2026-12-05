---
name: cloud-engineering
description: >-
  Plans or reviews infrastructure-as-code changes for resource ownership,
  environment isolation, and safe rollout. Use for Terraform resource
  changes or environment configuration. Do not use for routine application
  changes or to infer infrastructure from a project name.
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
   environment, intended principal, and consumers. If ownership is unclear,
   do not create a second definition.
2. Separate planned creation, update, replacement, and deletion. Pay
   particular attention to shared identities, secrets, and persistent data.
   Keep credentials out of configuration, fixtures, and reports.
3. Run the repository's local formatting and validation checks. Review a
   plan only in the intended environment with authorized access. Redact
   sensitive values before sharing plan evidence.
4. Keep apply and state edits within their authorized workflow.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| The resource looks absent, so add a second definition. | Identify the configuration and state owner before planning creation. |

## Red Flags

- A shared identity, secret, or persistent resource is replaced without identifying consumers.

## Verification

- [ ] Record local format and validation results and the evidence for planned actions.
- [ ] Report the blast radius, sequence, rollback limits, and unverified items. Redact sensitive values.
