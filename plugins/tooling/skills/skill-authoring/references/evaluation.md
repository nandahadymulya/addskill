# Skill evaluation

Inspired by [Anthropic's Skill Creator](https://github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md).
The format spec and the evaluation workflow are separate.

## Activation

Use realistic prompts without naming the skill. Include a likely match, a
variant phrasing, a near-miss that shares vocabulary, and a request that tempts
the agent to skip a required check. Record whether the client activated the
skill for each prompt. Manual invocation can verify parts of the procedure.

## Output quality

Use the same prompt, fixture, and client settings with the new skill and
without it. For a revision, use the previous version as the baseline. Compare
evidence against criteria defined before viewing outputs: required content,
correct files, and boundaries that must not be crossed. Review subjective
quality separately instead of presenting it as a deterministic check.

Use independent sessions if practical. Report client and model when known.
When the client exposes no activation signal, report selection as unverified.
When no controlled baseline is available, report the observed output and leave
the comparative result unverified.

## Iterate

Revise based on observed failures, not one exact prompt. Rerun the failures
and several previously successful cases before proposing the change.
