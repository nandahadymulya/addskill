---
name: technical-writing
description: >-
  Writes and revises repository and product documentation using verified
  project sources. Use for an existing README, contributor guide, setup or
  deployment page, or documentation navigation, including a request to mark a
  documented command or step as verified. Do not use to scaffold a new
  repository or write a standalone personal knowledge note.
metadata:
  author: nandahadymulya
---

# Technical Writing

## Overview

Give the reader a verifiable next action using the project's current behavior and sources.

## When to Use

- Write or revise project docs, an existing README, contributor or deployment guidance, or navigation.
- Mark or question whether a documented command or step is verified.
- Use repository setup for a new scaffold and a knowledge workflow for an independent note.

## Core Process

1. Read the current page and find its intended reader and next action.
   Decide whether the change replaces a section, links to a canonical
   source, or adds a page. Preserve existing constraints and warnings.
2. Trace commands, configuration, examples, and linked destinations to their
   current source: scripts, workflows, implementation, or types. For deployment, distinguish supported paths
   from examples. Omit unverified URLs and state any instruction you
   could not confirm.
3. Keep the entry page short when a maintained destination has the detail.
   When moving content, check the moved page and update inbound links and
   navigation in the same diff.
4. Verify with documented safe checks or disposable fixtures where possible.
   Follow project rules for any command with external side effects, and ask
   before running one that would deploy or change shared infrastructure
   outside the task. Report what **ran**, what was **checked against source
   only**, and what **could not be verified**. For example: "The setup command
   matches the package script. Deployment was inspected in the workflow and
   not executed."

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| The docs build passed, so its commands are safe. | Check each command against the implementation and the supported execution path. |

## Red Flags

- A moved page leaves stale inbound links, or a deployment example reads as a supported procedure.

## Verification

- [ ] Check local links and copyable commands, and run the docs build when available.
- [ ] Separate executed, source-checked, and unverified instructions.
