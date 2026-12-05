---
name: skill-authoring
description: >-
  Authors and evaluates portable Agent Skills packages. Use to draft or revise
  a SKILL.md, refine its triggers, or review test evidence for automatic
  activation and output quality. Do not use when the task is only to install a
  skill package.
metadata:
  author: nandahadymulya
  icon: file
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Skill Authoring

## Overview

Draft portable skill packages and verify how clients select and execute them.

## When to Use

- Draft or revise a skill, refine activation triggers, or evaluate its test evidence.
- Use the target project's installation workflow when the task is only to install a package.

## Core Process

1. Determine the task, expected output, and closest request that should not
   use this skill. Read the consuming repository's authoring rules.
2. Use the [format guide](references/format.md) to draft or review the package.
   Keep routing and essential constraints in `SKILL.md`. Move detail to a
   bundled reference when it applies to a particular mode. Keep client-specific
   installation and shortcuts outside the portable workflow.
3. Validate the package in isolation. Use the
   [evaluation guide](references/evaluation.md) for behavior checks with
   fixtures that cannot trigger real writes or expose sensitive data. Run only
   authorized checks.
4. Revise weak triggers or instructions and rerun the affected cases.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Manual invocation proves automatic selection works. | Record it as a procedure check and test selection with an unlabelled prompt. |

## Red Flags

- Required references fail when the package is copied, or a behavior verdict has no observed client evidence.

## Verification

- [ ] Package validation records the checks of YAML, name, required sections, dependencies, and
  relative paths in the isolated copy.
- [ ] Automatic selection records the client and the observed result for each test
  prompt. Mark selection unverified when the client supplies no activation signal.
- [ ] Output quality records the criteria met against the baseline. Report a manual
  invocation as a procedure check and name any comparison that could not run.
