---
name: repo-scaffolding
description: >-
  Initializes a Git repository or sets up its initial baseline of root
  project and governance files. Use for a new local or hosted repository
  or an explicit repository-wide baseline setup. Not for routine edits
  to existing docs or citations, wiki updates, or visibility changes.
compatibility: >-
  Requires a writable workspace and Git. The optional entry-file helper requires
  a POSIX shell, and its default form requires symlink support. Hosted
  creation requires authenticated access to the selected host and owner
  namespace.
metadata:
  author: nandahadymulya
  icon: folder
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Repo Scaffolding

## Overview

Create a repository baseline that fits its profile, audience, and publishing scope.

## When to Use

- Initialize a local or hosted repository or establish a repository-wide baseline by request.
- Route routine docs and citation edits, wiki updates, and visibility changes to their own workflows.

## Core Process

1. Resolve the project name, purpose, destination, and audience. For hosted
   creation, confirm authorization, host, owner, and explicit public/private
   visibility. Prepare locally if publication is not authorized or visibility
   is unknown. Do not overwrite files or change an existing repo's visibility.
2. Read the [scaffolding profile](references/specification.md) first. Build the
   file plan in order: profile baseline, audience requirements, then applicable
   conditional files. Visibility does not choose the profile or license.
   Open a template only after its file is selected. Do not read product docs,
   citation, or conduct references for a minimal setup unless the requested
   scope or governing policy makes that file applicable.
3. Render for the audience. For public output, use public-safe examples. For
   private output, use approved access-scoped links and omit public badges
   and invitations. For local work, omit hosted affordances. If a link or
   reporting route cannot be verified, omit optional links and badges. Ask for
   approved input if a required field cannot be completed; continue independent
   work locally. Never guess a destination or publish a placeholder.
4. Keep project rules in `AGENTS.md` and enforceable requirements in
   `CONSTRAINTS.md`. If Claude Code support was requested, create and verify
   `CLAUDE.md` using the [Claude reference](references/claude.md): a relative
   symlink by default, or a regular import file when the owner requires a
   symlink-free checkout. Keep an existing entry unless the owner authorizes a
   migration. Load [NOTICE guidance](references/notice.md) when governing
   terms require notices.
5. Run the scaffold checks below before an authorized public push, inspect
   staged content for private material, and publish only the intended scaffold.
   Do not change collaborators, integrations, secrets, or branch rules unless
   requested.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Public visibility tells us which license and profile to use. | Select the profile by purpose and the license by governing terms. |

## Red Flags

- A required value is invented, an existing file is overwritten, or a public link reveals private material.

## Verification

- [ ] Check required files, unresolved placeholders, links, the selected `CLAUDE.md` form, and gate claims.
- [ ] For hosted work, confirm owner, name, visibility, and default branch. Report omitted files or checks.
