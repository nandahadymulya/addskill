---
name: code-engineering
description: >-
  Implement a bounded change in an existing repository from an agreed brief
  or acceptance criteria. Use for feature slices and bug fixes with a clear
  scope. Do not use for architecture exploration or test-only verification.
metadata:
  author: nandahadymulya
---

# Code Engineering

## Work from a bounded brief

1. Name the observable behavior, repositories allowed to change, and
   nearby behavior that should remain untouched. Read the target repo's
   instructions before choosing a validation command.
2. Trace the actual path from caller to output. For a bug, first capture
   a regression case that fails for the reported reason, or document why
   a reproduction is not available.
3. Change the owning boundary and its tests. If the fix crosses repos or
   requires a public contract change outside the brief, surface that decision
   before widening the patch. Do not weaken a constraint to pass a check.
4. Map the diff and tests back to the brief. Report the exact checks run,
   their outcomes, and what remains unverified.
