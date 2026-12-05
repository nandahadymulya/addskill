---
name: testing
description: >-
  Plans and runs verification against acceptance criteria. Use for regression
  checks, a focused smoke test, or evidence that a change is ready for
  review. Do not use when the request is to implement the fix itself.
metadata:
  author: nandahadymulya
---

# Testing

## Overview

Map acceptance criteria to observed results and expose gaps in release or review evidence.

## When to Use

- Run a focused smoke test, regression check, or readiness verification.
- Route implementation of a fix to the change owner.

## Core Process

1. Record the revision, test environment, and the behavior to prove. Map
   each acceptance criterion to an observable result and choose the nearest
   existing test entry point.
2. Cover the expected path plus a neighboring failure or boundary case.
   Use synthetic data and avoid shared-environment writes unless approved.
3. Distinguish failed product assertions, broken fixtures, environment
   blockers, and checks that were never run. Retry a flaky check only if
   the original failure remains visible in the report.
4. Set the overall result from the per-criterion evidence. Keep every
   observed requirement failure visible. A required scenario that is blocked,
   unrun, or invalid prevents a complete pass, so name the smallest check
   that would close the gap. Ask when a missing criterion would change the
   verdict, and set no verdict on proposed criteria. For example: "Create flow
   passed. Duplicate detection is blocked by a missing fixture. Verification
   is incomplete."

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| A retry passed, so report the suite as green. | Keep the original failure visible and report both observed results. |

## Red Flags

- A failed assertion is reported as an environment problem without evidence, or a skipped check is counted as run.

## Verification

- [ ] Report the revision, environment, scenario, command or action, observed result, and any gap for each criterion.
- [ ] The overall result matches the per-criterion evidence, with no complete pass while a required scenario is blocked, unrun, or invalid.
- [ ] Name the smallest check that would close each gap.
