# Skill Anatomy

An AddSkill package explains when to use a skill, what steps to follow, and
how to verify the result.

## Directory Layout

In AddSkill, each skill is self-contained inside its domain:

```text
plugins/<domain>/skills/
└── skill-name/
    ├── SKILL.md          # Required: frontmatter + runtime instructions
    ├── scripts/          # Optional: runnable helpers
    ├── references/       # Optional: skill-specific reference documentation
    ├── assets/           # Optional: templates and static resources
    └── README.md         # Optional: human-facing only; no runtime instructions
```

`SKILL.md` is the only required file. Add `scripts/`, `references/`, or
`assets/` only when the skill actually needs them.

A skill describes a procedure, not a grant of permissions. Its core workflow
must run without files outside the package or another skill.

## Writing the Description

Clients can use the frontmatter `description` to decide whether to load a
skill. Write it for an activation decision, not a sales pitch:

- State what the skill does and when it should activate.
  Disambiguate nearby tasks when needed.
- Do not summarize the workflow. If the description contains process steps,
  agents
  may follow the summary instead of reading the full `SKILL.md`.
- Do not repeat the description verbatim in the body unless more context is
  needed.

## Required Section Structure

Use these six level-2 headings in every AddSkill `SKILL.md`, with the exact
names and order below. Each heading appears once. Put optional subsections
under them with `###`. The [validator policy](../scripts/validation/skills.yml)
sets the order and `bun run check:skills` enforces it.

```markdown
# Skill Title

## Overview
One or two sentences explaining what this skill does and why it matters.

## When to Use
- Triggering conditions (symptoms, task types)
- When NOT to use (exclusions)

## Core Process
Step-by-step workflow ordered by dependency.
Include decision points, concrete commands, or examples where they help.

## Common Rationalizations
| Rationalization | Reality |
|---|---|
| Excuse agents use to skip steps | Why the excuse is wrong |

## Red Flags
- Observable signs that the skill is being violated
- Things to watch for during review or self-check

## Verification
Confirm before claiming completion:
- [ ] Verifiable exit criteria backed by evidence
```

### Section Purposes

- Overview: Explain what this skill does and why the procedure matters.
- When to Use: Helps agents and humans decide whether the skill applies. Include
  both positive triggers and negative exclusions.
- Core Process: The actionable workflow. Be specific; "Run the focused test
  command
  and confirm all assertions pass" beats "Make sure the tests work". Ask the
  user
  only when a missing decision would materially change the outcome.
- Common Rationalizations: Excuses agents use to cut corners (e.g., "This is
  simple
  enough to skip verification"), paired with factual rebuttals. Put critical
  boundaries right beside the steps they govern.
- Red Flags: Observable behaviors indicating the workflow is being bypassed.
- Verification: Concrete exit criteria. Every checkbox should require observable
  evidence (command output, build result, diff, etc.). If a check cannot run,
  state
  what was verified and what remains unknown; never substitute confidence for
  evidence.

## Layering Detail & Context Efficiency

Clients that use progressive disclosure can discover a skill from its metadata
before reading the full `SKILL.md`. Keep that load cheap:

- Progressive disclosure: Keep the core procedure in `SKILL.md` and link to
  `references/` or `assets/` from the exact step where they become useful.
- Keep references one level deep: Link directly from `SKILL.md` to supporting
  files
  rather than chaining through intermediate docs.
- Use a bundled script when it makes a repeatable step easier to run or
  verify. Keep
  output useful and concise.
- Cite external sources: If a file in `references/` summarizes external
  documentation, end it with a `## References` section linking to the original
  sources. Original material needs no empty section.

## Writing Principles

1. Process over knowledge. Skills are workflows, not reference docs. Steps,
   not facts.
2. Specific over general. Concrete actions beat vague advice.
3. Evidence over assumption. Every verification step requires proof.
4. Anti-rationalization. Explain why a tempting shortcut would make the result
   unreliable.
5. Token-conscious. Every section must earn its place. If removing it would not
   change agent behavior, remove it.
6. Model-neutral. Write the procedure, not the workaround.

## Write the Procedure, Not the Workaround

Skills run across different clients and model generations. A step added only
because
one model mishandles a call constrains stronger models and wastes turns.

Do not require a specific model or private client tool when a portable
capability
works. Describe the capability ("run the test suite", "edit the file"). Record
genuine tool or version requirements in `compatibility`.

Watch for two smells:

- Over-specified mechanics: Prescribing exact command syntax or serialization
  details when stating the goal is enough.
- Fragmented diagnostics: Multi-step inspection sequences where a single check
  confirms the same thing.

## Before Shipping

1. [Run skill validation](../CONTRIBUTING.md#validate-skills).
2. Test behavior with three prompts:
   - One that should activate the skill.
   - One that should not activate the skill.
   - One that tempts the agent to skip verification.

Passing validation checks the package; testing the prompts checks the behavior.

## References

- [Addy Osmani's Skill
  Anatomy](https://github.com/addyosmani/agent-skills/blob/main/docs/skill-anatomy.md)
- [Agent Skills specification](https://agentskills.io/specification)
