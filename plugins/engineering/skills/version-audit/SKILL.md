---
name: version-audit
description: >-
  Checks version pins and candidates against official sources and project
  constraints. Use before adding, upgrading, or reviewing a pin for a runtime,
  dependency, command-line tool, or CI action. Do not use to apply upgrades
  outside the requested scope or to publish a release.
metadata:
  author: nandahadymulya
---

# Version Audit

## Overview

Choose or review a version pin using upstream evidence and the repository's actual execution path.

## When to Use

- Verify a new or existing pin for a dependency, runtime, CLI, or CI action.
- Apply upgrades only within the maintainer's requested scope and follow the separate release workflow for publication.

## Core Process

1. **Inventory the pins.** Read the manifest, lockfile, runtime constraints,
   CI setup, and release scripts. Distinguish which version the repository
   declares, resolves, and actually invokes. Record exact package names or
   workflow actions so similarly named tools are not confused.
2. **Verify the candidate.** Use its official registry or release page for
   stable and prerelease versions. Read the upstream upgrade guide or release
   notes for changed commands, config, runtime minima, and paired tools.
   Link the exact release and relevant sections. Mark anything unverified
   when upstream is unavailable; don't guess a version or tag.
3. **Choose based on compatibility.** Prefer a supported stable version that
   meets project policy, not automatically the highest number. Check the
   locked transitive changes, pinned action revision, runner OS, package
   manager, and scripts affected by the upgrade.
4. **Prove it through the real entry point.** Use the repo's package manager.
   Run a frozen install and the checks that exercise the changed behavior.
   Test release tooling with a disposable fixture; do not publish, move a
   production tag, loosen approvals, or add permissions just to test it.
5. **Recommend.** State one outcome: adopt the candidate, keep the current
   pin, or leave the decision pending. Name any required official source or
   compatibility check that was unavailable. Do not recommend adoption while
   one is missing.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| The latest release is the safest pin. | Check the supported versions, compatibility constraints, and affected callers first. |

## Red Flags

- The reported version comes from a manifest alone, or a release test requires moving a production tag.

## Verification

- [ ] Record current and candidate pins, compatibility requirements, exact upstream sources, checks, and remaining gaps.
- [ ] Recommend adopt, keep, or pending, and give the evidence for it.
