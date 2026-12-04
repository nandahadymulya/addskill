---
name: cicd-and-automation
description: >-
  Audit or change how repository events reach CI, deployment, and release
  environments. Use for pipeline triggers, gates, or hotfix and rollback
  flow. Do not use for a failing unit test with an otherwise correct
  pipeline.
metadata:
  author: nandahadymulya
---

# CI/CD and Automation

## Trace the path before editing

1. Read the repository's workflow files, branch policy, and release docs.
   Trace each supported event through filters, job conditions, artifacts,
   and deployment environments. Mark unverified service settings as unknown.
2. Record the expected destination and approval gate for each supported
   event. Compare a permitted event with a nearby event that must not deploy.
   A passing build is not evidence that promotion or rollback works.
3. Change the smallest routing layer that owns the mismatch. Preserve
   environment protections, workflow permissions, and artifact identity.
   Do not invent a branch convention or perform a live deployment to test it.
4. Verify the positive and negative event cases against the new configuration.
   Report what was tested in CI versus only read from files.
