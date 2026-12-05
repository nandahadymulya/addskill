---
name: sound-engineering
description: >-
  Plans and verifies changes that affect audio output. Use for DSP behavior,
  gain staging, parameter smoothing, presets, or an audio-engine version
  update. Do not use for audio product copy or UI changes that cannot affect
  the signal.
metadata:
  author: nandahadymulya
---

# Sound Engineering

## Overview

Compare a changed signal path with a repeatable baseline and report the evidence.

## When to Use

- Check DSP, gain, parameter, preset, or engine changes that affect the signal.
- Route copy and UI edits that leave the signal unchanged to their own workflows.

## Core Process

1. Before comparing builds, take the acceptance criteria and required test
   coverage from the task or the consuming repository. Where they leave a
   gap, label any criterion you suggest as a proposal.
2. Record the signal path, baseline revision, and expected audible change.
   Choose repeatable input, sample rate, block size, presets, and gain.
   Match playback levels when judging sound quality.
3. Include settings near the changed boundary. Check relevant cases such as
   silence, loud bursts, bypass transitions, automation, or extreme parameter
   values. Compare rendered measurements and listening observations separately.
4. For a shared engine update, identify affected consumers before claiming
   the suite passes. Do not replace baselines to make a failed comparison
   disappear.
5. Give a verdict from the recorded evidence:
   - **Pass:** every required check has a defined criterion and evidence that
     meets it.
   - **Fail:** observed evidence violates a required criterion. List any
     remaining gaps too.
   - **Inconclusive:** criteria or required evidence are missing and no
     failure is established.

   A verification plan lists the evidence to collect and leaves execution
   pending. Report measurements and listening observations separately, and
   say whether listening occurred.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Replace the baseline after a failed render. | Preserve the comparison and account for the difference first. |
| The build passed and one peak matches, so sign off. | Required checks without evidence make the result Inconclusive. |

## Red Flags

- Playback levels differ, or a shared engine change has untracked consumers.
- A passing threshold is invented, or an unrun check is counted as passed.

## Verification

- [ ] Name the source of each acceptance criterion and mark proposals.
- [ ] Report baseline revision, render settings, checks, and whether listening occurred.
- [ ] State Pass, Fail, or Inconclusive from the evidence, or that execution is pending for a plan.
- [ ] Name any untested host, preset, or signal path.
