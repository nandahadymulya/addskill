---
name: code-engineering
description: >-
  Implements a bounded change in an existing repository from an agreed brief
  or acceptance criteria. Use for feature slices and bug fixes with a clear
  scope. Do not use for architecture exploration or test-only verification.
metadata:
  author: nandahadymulya
---

# Code Engineering

## Overview

Implement one agreed behavior change and show how the diff and checks meet its acceptance criteria.

## When to Use

- Implement a scoped feature or bug fix in an existing repository.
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

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Relax the check because the implementation is close enough. | Preserve the constraint and fix the owning code or report the blocker. |

## Red Flags

- A patch widens a public contract or crosses repositories outside the brief.

## Verification

- [ ] Map the diff and tests to the agreed behavior and report the exact checks, outcomes, and evidence gaps.
