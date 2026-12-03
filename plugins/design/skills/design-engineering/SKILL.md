---
name: design-engineering
description: >-
  Design a usable product flow and hand it off with interaction states and
  acceptance criteria. Use for a prototype, wireframe, or design-system
  behavior. Do not use for standalone banners, icons, logos, or a production
  implementation with a completed design.
metadata:
  author: nandahadymulya
---

# Design Engineering

## Describe the behavior before polishing

1. Name the user decision, entry point, success condition, and escape
   route. Read the product's existing components and interaction patterns.
2. Draw the shortest complete route and add the states it actually needs:
   loading, empty, error, recovery, or lack of permission. Specify which
   state holds user input and which action can safely be repeated.
3. Annotate focus entry and return, input errors, keyboard operation, and
   what changes on a narrow screen. Write user-facing labels at the point
   where the action occurs.
4. Hand off the flow, states, copy, unresolved decisions, and observable
   acceptance checks. Label prototype-only behavior so it is not mistaken
   for a shipping implementation.
