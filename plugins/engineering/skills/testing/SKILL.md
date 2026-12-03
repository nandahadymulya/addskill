---
name: testing
description: >-
  Plan and run verification against acceptance criteria. Use for regression
  checks, a focused smoke test, or evidence that a change is ready for
  review. Do not use when the request is to implement the fix itself.
metadata:
  author: nandahadymulya
---

# Testing

## Report evidence, not just green checks

1. Record the revision, test environment, and the behavior to prove. Map
   each acceptance criterion to an observable result and choose the nearest
   existing test entry point.
2. Cover the expected path plus a neighboring failure or boundary case.
   Use synthetic data and avoid shared-environment writes unless approved.
3. Distinguish failed product assertions, broken fixtures, environment
   blockers, and checks that were never run. Retry a flaky check only if
   the original failure remains visible in the report.
4. Report scenario, command or action, observed result, and any gap. State
   what evidence would close a blocked criterion.
