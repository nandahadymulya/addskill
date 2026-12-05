---
name: code-engineering
description: >-
  Implements bounded changes in existing repositories. Use for a feature
  slice or bug fix with a clear scope, including a small one-file fix.
  Do not use for architecture exploration or test-only verification.
metadata:
  author: nandahadymulya
---

# Code Engineering

## Overview

Implement one agreed behavior change and show how the diff and checks meet its acceptance criteria.

## When to Use

- Implement a scoped feature or bug fix in an existing repository, including a one-file fix.
- Use architecture exploration or verification workflows for requests limited to those outcomes.

## Core Process

1. Name the observable behavior, repositories allowed to change, and
   nearby behavior that should remain untouched. Read the target repo's
   instructions before choosing a validation command.
2. Trace the actual path from caller to output. For a bug, first capture
   a regression case that fails for the reported reason, or document why
   a reproduction is not available.
3. Change the owning boundary and its tests. If the fix crosses repos or
   requires a public contract change outside the brief, surface that decision
   before widening the patch. Do not weaken a constraint to pass a check.
4. At handoff, give the exact check and observed result for each acceptance
   criterion, including any that failed, was blocked, or did not run. Report
   scope growth and unrelated baseline failures. For example: "Empty input
   returns a validation error: focused test passed. Legacy import: pending,
   fixture missing."

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Relax the check because the implementation is close enough. | Preserve the constraint and fix the owning code or report the blocker. |
| Another test passed, so the criterion is covered. | Each criterion needs its own observed result or a named gap. |

## Red Flags

- A patch widens a public contract or crosses repositories outside the brief.

## Verification

- [ ] Each acceptance criterion has its exact check and observed result, or is named as failed, blocked, or unrun.
- [ ] The diff stays within the brief, and scope growth and baseline failures are reported.
