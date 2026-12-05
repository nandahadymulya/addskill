---
name: github-workflow
description: >-
  Drafts and updates GitHub issues, issue forms, and pull requests. Use when
  preparing a reviewable handoff in the target repository's conventions or
  linking work to existing issues. Do not use for pipeline configuration or a
  request to merge without preparing a handoff.
metadata:
  author: nandahadymulya
---

# GitHub Workflow

## Overview

Prepare a reviewable GitHub handoff grounded in the repository and its conventions.

## When to Use

- Draft or update an issue, issue form, or pull request, or link work to an existing issue.
- Route pipeline changes and merge-only requests to their own workflows.

## Core Process

- **Issue:** search for existing open and closed reports when available.
  Separate observed behavior, expected behavior, and reproduction. For a
  feature, capture the user outcome and independently checkable criteria.
  Verify labels against the target repository rather than guessing. Record
  what the duplicate search and label check found, or that they could not run.
- **Pull request:** confirm the base and head, read the actual diff, and
  explain the intent and risk. List checks that ran and call out ones that
  did not. Describe rollout only when the repository or maintainer confirms it.
- **Issue form:** start from the current templates and preserve existing
  routing. Check that the YAML parses, inspect validation and required
  fields, and confirm that every field has a clear purpose. Check that routed
  labels and destinations still exist, and flag any you cannot confirm.

In the handoff, name the target repository and artifact, separate verified
facts from unknowns, and record any external action still awaiting
authorization. For example: "The issue form YAML parses. The label and triage
destination need repository confirmation."

A draft is not permission to create, comment, close, merge, or push. Follow
the user's authorization and the target repository's review rules.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Reuse the planned base and head in the PR. | Confirm the actual refs and diff before describing the change. |

## Red Flags

- The handoff assigns unverified labels, claims missing checks passed, or changes an issue form's routing.

## Verification

- [ ] Issues have a reproducible observation or independently checkable feature criteria.
- [ ] Pull requests match the actual refs and diff and report checks accurately.
- [ ] Issue forms parse, preserve routing, and report the status of required fields and routed destinations.
- [ ] The target, unknowns, and pending authorization are named.
