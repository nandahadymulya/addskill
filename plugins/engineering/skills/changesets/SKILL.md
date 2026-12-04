---
name: changesets
description: >-
  Use when a repository uses Changesets to record release intent, choose a
  SemVer bump, write a changeset, or decide whether a version PR is ready.
  Do not use for general CI routing or to publish a release without approval.
metadata:
  author: nandahadymulya
---

# Changesets

1. **Read the repo's release policy.** Check `.changeset/config.json`, package
   manifests, recent changesets, release workflows, and contribution docs.
   Identify the affected package names and whether versions are linked or fixed.
   If Changesets isn't configured, don't add it as part of an unrelated change.
2. **Classify the user impact.** Patch fixes existing behavior; minor adds a
   compatible capability; major changes or removes a public contract. Follow
   the repository's explicit pre-1.0 policy. For internal-only or docs-only
   changes, skip the bump unless the repo requires an empty changeset.
3. **Record the release intent.** Add one focused changeset for the change
   using the repo's package-manager command or conventions. Include only the
   affected packages and describe the user-visible impact and any migration
   step. Do not manually bump manifests or rewrite generated changelogs when
   the version workflow owns them.
4. **Verify the stage.** Check the changeset against the diff and run the repo's
   validation. Confirm separately whether a version PR exists, a tag exists,
   a draft exists, or a release is public. A version PR is not publication.
   Don't merge, tag, or publish unless authorized, and preserve required
   approval gates.

Read [examples and release stages](references/release-flow.md) for bump
examples, deferring a release, or diagnosing a missing version PR.
