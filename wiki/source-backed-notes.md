# Write a source-backed note

A reusable note should let the next reader tell what was observed, what was
inferred, and what could change the answer. A link to a whole document is
not enough when only one section supports the claim.

## A practical structure

1. **Claim:** State the smallest useful conclusion, with its scope.
2. **Evidence:** Link to the exact public source, section, or revision that
   supports it. If the result comes from a test, record what was tested.
3. **Limitation:** Say what the result does not establish. If two sources
   disagree, keep both visible instead of silently picking a winner.

## Example

Consider a synthetic test where a sample skill passes a local format validator.
The supported claim is that the tested package passed those structural checks.
It does not establish that every client will discover or invoke the skill.
That distinction also applies to
[Skillkit's validator](../docs/skills-validation.md#markdown-body).

If an invocation test is added later, update this kind of claim with the client
and test scope rather than replacing a narrow result with a blanket
compatibility claim.

## Related workflow

The [Second Brain skill](../plugins/knowledge/skills/second-brain/SKILL.md)
keeps capture separate
from synthesis. Its [compile reference](../plugins/knowledge/skills/second-brain/references/compile.md)
shows how to cite a capture while drafting a wiki update.
