---
name: git-workflow-and-versioning
description: >-
  Organizes work in Git using safe branch changes, focused commits, and
  deliberate synchronization. Use when moving a commit, preparing a branch,
  splitting staged changes, reconciling with upstream, reporting whether a
  branch is in sync, or recording release intent. Do not use to draft issues
  or PRs, configure CI, or publish a release.
compatibility: Requires Git and access to the target checkout.
metadata:
  author: nandahadymulya
---

# Git Workflow and Versioning

## Overview

Put a focused change on the agreed branch and verify exactly what Git recorded.

## When to Use

- Prepare a branch, organize commits, reconcile with upstream, or record release intent.
- Move a commit to another branch, or report whether a branch is in sync with upstream.
- Use the appropriate handoff, CI, or release workflow for issues, pull requests, pipelines, or publication.

## Core Process

1. **Inspect the checkout.** Confirm the branch, upstream, worktree, and
   staged, unstaged, and untracked changes. Read the repository's Git
   conventions. Separate the requested changes from work already in progress.
2. **Choose the branch.** Use the project's agreed base and workflow. Fetch
   before comparing with a remote branch when access is available, and say
   whether the remote ref was refreshed. If the fetch fails, describe
   divergence against the last fetched tracking ref only and report current
   remote alignment as unverified. Inspect divergence before deciding whether
   to fast-forward, merge, or rebase.
   Do not switch, overwrite, or stash unrelated work without agreement.
3. **Prepare one change per commit.** Stage only the intended paths or hunks.
   Inspect `git diff --cached` for unrelated changes, secrets, and generated
   files. Run the checks relevant to that change. If the index already contains
   unrelated edits, leave it intact and resolve ownership before committing.
4. Check the user's authorization before pushing, merging, or rewriting shared history.

For more examples, read [Branch and commit checks](references/branch-and-commit.md).
If the repo uses Changesets and the change affects users, see
[Record release intent](references/changesets.md). That reference is optional;
the Git workflow does not require Changesets.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| Stage everything because this is the current task. | Inspect the index and working tree for unrelated work before staging. |
| The fetch failed, but the branch looked current, so call it synced. | A stale tracking ref cannot show the remote's current state. |

## Red Flags

- A branch switch affects unrelated edits, or a sync is attempted before checking divergence.

## Verification

- [ ] Report the resulting branch and commit, files changed, uncommitted work, and any checks that did not run.
- [ ] Any sync claim names the upstream and whether it was refreshed.
