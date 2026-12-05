---
name: technical-writing
description: >-
  Writes or revises repository and product documentation from verified project
  files. Use for an existing README, contributor guide, setup or deployment
  page, or documentation navigation. Do not use to scaffold a new repository
  or write a standalone personal knowledge note.
metadata:
  author: nandahadymulya
---

# Technical Writing

## Overview

Give the reader a verifiable next action using the project's current behavior and sources.

## When to Use

- Write or revise project docs, an existing README, contributor or deployment guidance, or navigation.
- Use repository setup for a new scaffold and a knowledge workflow for an independent note.

## Core Process

1. Read the current page and find its intended reader and next action.
   Decide whether the change replaces a section, links to a canonical
   source, or adds a page. Preserve existing constraints and warnings.
2. Verify commands against scripts or workflows and interfaces against
   implementation or types. For deployment, distinguish supported paths
   from examples. Omit unverified URLs and state any instruction you
   could not confirm.
3. Keep the entry page short when a maintained destination has the detail.
   When moving content, update inbound links and navigation in the same diff.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| The docs build passed, so its commands are safe. | Check each command against the implementation and the supported execution path. |

## Red Flags

- A moved page leaves stale inbound links, or a deployment example reads as a supported procedure.

## Verification

- [ ] Check local links and copyable commands, and run the docs build when available.
- [ ] Report instructions or checks that could not be verified.
