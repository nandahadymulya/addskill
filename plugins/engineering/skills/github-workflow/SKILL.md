---
name: github-workflow
description: >-
  Draft or update a GitHub issue, issue form, or pull request using the
  target repository's conventions. Use when preparing a reviewable handoff
  or linking work to existing issues. Do not use for pipeline configuration
  or a request to merge without preparing a handoff.
metadata:
  author: nandahadymulya
---

# GitHub Workflow

## Issue or pull request

- **Issue:** search for existing open and closed reports when available.
  Separate observed behavior, expected behavior, and reproduction. For a
  feature, capture the user outcome and independently checkable criteria.
  Verify labels against the target repository rather than guessing.
- **Pull request:** confirm the base and head, read the actual diff, and
  explain the intent and risk. List checks that ran and call out ones that
  did not. Describe rollout only when the repository or maintainer confirms it.
- **Issue form:** start from the current templates and preserve existing
  routing. Check that the YAML parses and every field has a clear purpose.

A draft is not permission to create, comment, close, merge, or push. Follow
the user's authorization and the target repository's review rules.
