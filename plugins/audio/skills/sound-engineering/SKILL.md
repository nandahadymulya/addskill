---
name: sound-engineering
description: >-
  Plan and verify a change that affects audio output. Use for DSP behavior,
  gain staging, parameter smoothing, presets, or an audio-engine version
  update. Do not use for audio product copy or UI changes that cannot affect
  the signal.
metadata:
  author: nandahadymulya
---

# Sound Engineering

## Keep the comparison fair

1. Record the signal path, baseline revision, and expected audible change.
   Choose repeatable input, sample rate, block size, presets, and gain.
   Match playback levels when judging sound quality.
2. Include settings near the changed boundary. Check relevant cases such as
   silence, loud bursts, bypass transitions, automation, or extreme parameter
   values. Compare rendered measurements and listening observations separately.
3. For a shared engine update, identify affected consumers before claiming
   the suite passes. Do not replace baselines to make a failed comparison
   disappear.
4. Report render settings, checks, and whether listening actually happened.
   Name any untested host, preset, or signal path.
