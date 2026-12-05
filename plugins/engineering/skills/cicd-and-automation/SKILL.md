---
name: cicd-and-automation
description: >-
  Audits and updates CI/CD event routing and release gates. Use for pipeline
  triggers, deployment approvals, or hotfix and rollback flow. Do not use for
  a failing unit test with an otherwise correct pipeline.
metadata:
  author: nandahadymulya
---

# CI/CD and Automation

## Overview

Trace repository events to their CI, deployment, and release gates using configuration and run evidence.

## When to Use

- Audit or change a pipeline trigger, deployment approval, hotfix, or rollback route.
- Use product debugging for an isolated test failure in a correctly routed pipeline.

## Core Process

1. Read the repository's workflow files, branch policy, and release docs.
   Trace each affected event through workflow filters, job conditions,
   artifact handoffs, and deployment environments.
2. Record the event and ref, expected workflow and job outcomes, and any
   artifact, destination, or approval gate for that route. Include a nearby
   event that should stop and identify the filter or job condition that stops
   it. For example, a release tag can reach a staging approval job while a
   pull request starts the workflow and runs only CI.
3. When a fix is requested, change the smallest routing layer that owns the
   mismatch. Follow the repository's branch convention and preserve
   environment protections, workflow permissions, and artifact identity.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| A passing build proves staging is protected. | Verify the hosted rule or an approval record for the deployment job. |

## Red Flags

- A workflow start is reported as deployment, or the artifact cannot be traced to its build.

## Verification

- [ ] Check the permitted and blocked routes. For each event and ref, record the
  expected outcome, evidence source, and observed workflow and job results.
  Label expectations based on configuration as static findings. Use logs or
  run records to confirm which jobs actually ran, skipped, or waited.
- [ ] Verify hosted approval rules using trusted environment settings or approval
  records. If you lack access, mark the rules unverified and name the missing
  evidence. Treat a passing build as evidence for the build stage only.
- [ ] Verify deployment and rollback routes with static checks and existing run
  records. Keep live operations within the authorized delivery or recovery
  process.
