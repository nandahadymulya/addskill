# Skill evaluation

Inspired by [Anthropic's Skill Creator](https://github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md).
The format spec and the evaluation workflow are separate.

## Activation

Use realistic, substantial prompts without naming the skill. Include a likely
match, a variant phrasing, and a near-miss that shares vocabulary. Record
whether the client activated the skill. Manual invocation can test the
workflow but does not measure automatic selection.

## Output quality

Use the same prompt, fixture, and client settings with the new skill and
without it. For a revision, use the previous version as the baseline. Compare
evidence against criteria defined before viewing outputs: required content,
correct files, and boundaries that must not be crossed. Review subjective
quality separately instead of presenting it as a deterministic check.

Use independent sessions if practical. Report client and model when known.
If the client exposes no activation signal or no controlled baseline is
available, say so and label the run as a manual check. A viewer, full benchmark
runner, or specialized grading subagent is optional.

## Iterate

Revise based on observed failures, not one exact prompt. Rerun the failures
and several previously successful cases before proposing the change.
