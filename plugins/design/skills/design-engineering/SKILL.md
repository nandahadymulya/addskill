---
name: design-engineering
description: >-
  Designs product flows and specifies interaction states for handoff. Use
  for a prototype, wireframe, or design-system
  behavior. Do not use for standalone banners, icons, logos, or a production
  implementation with a completed design.
metadata:
  author: nandahadymulya
---

# Design Engineering

## Overview

Hand off a product flow with the states, interactions, and checks needed to build it.

## When to Use

- Design a wireframe, prototype, or design-system interaction.
- Route standalone assets and implementation of a completed design to their own workflows.

## Core Process

1. Name the user decision, entry point, success condition, and escape
   route. Read the product's existing components and interaction patterns.
2. Draw the shortest complete route and add the states it actually needs:
   loading, empty, error, recovery, or lack of permission. Specify which
   state holds user input and which action can safely be repeated.
3. Annotate focus entry and return, input errors, keyboard operation, and
   what changes on a narrow screen. Write user-facing labels at the point
   where the action occurs.
4. Write each acceptance check for the main path and relevant edge states as
   a user action or system event paired with an observable outcome. Cover
   input retention, focus, safe repeats, and narrow screens where they affect
   the behavior. For example: "Given a failed save, retry keeps the edited
   values, and focus returns to the error summary."
5. Hand off the flow, states, copy, and checks. List unresolved product
   decisions separately, and ask when one would change input handling or the
   flow's outcome. Label prototype-only behavior and name the checks that
   remain for implementation.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| A polished happy path explains the interaction. | Specify the applicable error, recovery, and permission states. |

## Red Flags

- Input can disappear after an error, or keyboard focus has no destination on return.

## Verification

- [ ] The handoff traces entry, success, and escape, with copy for each relevant state.
- [ ] Each check pairs an action or event with an observable outcome.
- [ ] Unresolved decisions, prototype-only behavior, and checks left for implementation are listed.
