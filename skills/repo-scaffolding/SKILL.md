---
name: repo-scaffolding
description: >-
  Scaffolds a new local, public, or private Git repository with a tailored
  README, agent instructions, constraints, and governance docs. Use to
  initialize a repository or prepare its baseline files. Not for changing an
  existing repository's visibility.
compatibility: >-
  Requires a writable workspace and Git. The optional symlink helper
  requires a POSIX shell and symlink support. Hosted creation requires
  authenticated access to the selected host and owner namespace.
metadata:
  author: nandahadymulya
  icon: folder
  logo: assets/logo.svg
  logo-small: assets/logo-small.svg
---

# Repo Scaffolding

1. Resolve the project name, purpose, destination, and audience. For hosted
   creation, confirm authorization, host, owner, and explicit public/private
   visibility. Prepare locally if publication is not authorized or visibility
   is unknown. Do not overwrite files or change an existing repo's visibility.
2. Read the [scaffolding profile](references/specification.md). Choose minimal,
   agent-ready, or product independently of visibility. Use product when the
   user wants the full reference layout: centered README header when assets or
   badges exist, governance docs, and relevant flat product docs. Load only the
   references for files selected by the profile and project policy.
3. Render the files for the audience. Public scaffolds use public-safe examples
   and verified public links. Private scaffolds use approved internal links and
   reporting instructions instead of public badges, invitations, or issue links.
   For local work, omit hosted affordances. Do not invent a license, authors,
   badges, gates, supported releases, owners, or contact details.
4. Keep project rules in `AGENTS.md` and enforceable requirements in
   `CONSTRAINTS.md`. If Claude Code support was requested, create and verify the
   symlink using the [Claude reference](references/claude.md). Load
   [NOTICE guidance](references/notice.md) when governing terms require notices.
5. Check required files, unresolved placeholders, links, symlinks, and gate
   claims. Before an authorized public push, inspect staged content for private
   material and publish only the intended scaffold. For hosted work, verify
   owner, name, visibility, and default branch, then report any omitted files or
   checks. Do not change collaborators, integrations, secrets, or branch rules
   unless requested.
