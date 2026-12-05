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

1. Record the signal path, baseline revision, and expected audible change.
   Choose repeatable input, sample rate, block size, presets, and gain.
   Match playback levels when judging sound quality.
2. Include settings near the changed boundary. Check relevant cases such as
   silence, loud bursts, bypass transitions, automation, or extreme parameter
   values. Compare rendered measurements and listening observations separately.
3. For a shared engine update, identify affected consumers before claiming
   the suite passes. Do not replace baselines to make a failed comparison
   disappear.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Replace the baseline after a failed render. | Preserve the comparison and account for the difference first. |

## Red Flags

- Playback levels differ, or a shared engine change has untracked consumers.

## Verification

- [ ] Report baseline revision, render settings, checks, and whether listening occurred.
- [ ] Name any untested host, preset, or signal path.
