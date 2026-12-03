---
name: cloud-engineering
description: >-
  Plan or review infrastructure-as-code changes for resource ownership,
  environment isolation, and safe rollout. Use for Terraform resource
  changes or environment configuration. Do not use for routine application
  changes or to infer infrastructure from a project name.
metadata:
  author: nandahadymulya
---

# Cloud Engineering

## Establish ownership

1. Locate the configuration and state owner for the resource. Record the
   environment, intended principal, and consumers. If ownership is unclear,
   do not create a second definition.
2. Separate planned creation, update, replacement, and deletion. Pay
   particular attention to shared identities, secrets, and persistent data.
   Keep credentials out of configuration, fixtures, and reports.
3. Run the repository's local formatting and validation checks. Review a
   plan only in the intended environment with authorized access. Redact
   sensitive values before sharing plan evidence.
4. Report blast radius, sequence, rollback limits, and what remains
   unverified. A plan review does not authorize apply or state edits.
