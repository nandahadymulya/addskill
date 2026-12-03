---
name: skill-authoring
description: >-
  Authors and improves portable Agent Skills packages. Use when asked to
  create or revise a SKILL.md, clarify its activation boundaries, or compare
  how a skill performs against a baseline.
metadata:
  author: nandahadymulya
  category: tooling
  icon: file
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Skill Authoring

1. Determine the task, expected output, and closest request that should not
   use this skill. Read the consuming repository's authoring rules.
2. Draft a focused package using the [format guide](references/format.md).
   Put routing and essential constraints in SKILL.md. Put detail in references
   only when the agent can load it for a particular mode.
3. Check the package separately from its behavior. Validate its YAML, name,
   dependencies, and relative paths from an isolated copy.
4. Use the [evaluation guide](references/evaluation.md) to check automatic
   selection and output quality independently. Run only authorized tests;
   use fixtures that cannot trigger real writes or expose sensitive data.
5. Revise weak triggers or instructions, rerun the affected cases, and report
   exactly what passed. Distinguish a format check, a manual walkthrough, and
   a real client run. Do not claim client compatibility solely from lint.

Use the [Agent Skills specification](https://agentskills.io/specification) as
the format authority. Keep client-specific installation and shortcut guidance
outside the portable workflow.
