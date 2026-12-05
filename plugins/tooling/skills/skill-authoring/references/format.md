# Skill package format

Use the [Agent Skills specification](https://agentskills.io/specification) for
the portable baseline. Apply the target project's stricter profile separately.

- Name the folder and YAML `name` identically. Pick a name that describes
  the capability; let the description explain what it does and when to use it.
- Use YAML `description` to delimit the intended task from common near-misses.
  Keep `SKILL.md` concise; place large or conditional guidance in references.
- Add `compatibility` only for actual environment requirements, not marketing
  claims or a list of clients you have not tested.
- Resolve required assets and references inside the copied package. Add
  executable scripts only for a justified, repeatable operation. Do not rely
  on a consuming project's paths or permissions unless they are supplied.

```yaml
---
name: example-skill
description: >-
  Performs a specific workflow. Use for the named input and intended output.
---
```

Review [client implementation guidance](https://agentskills.io/client-implementation/adding-skills-support)
before making promises about discovery or invocation. A valid package does
not mean that every client loads it in every workspace.

## Section structure

Follow the target project's required headings and section order. When the
project uses the six-section anatomy, write `## Overview`, `## When to Use`,
`## Core Process`, `## Common Rationalizations`, `## Red Flags`, and
`## Verification` in that order. Put details under `###` subsections or link
to bundled references from the step that needs them. Run the project's skill
validator against a copy of the package.
