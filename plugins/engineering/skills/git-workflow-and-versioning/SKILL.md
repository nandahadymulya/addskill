---
name: git-workflow-and-versioning
description: >-
  Organizes work in Git using safe branch changes, focused commits, and
  deliberate synchronization. Use when preparing a branch, splitting staged
  changes, reconciling with upstream, or recording release intent.
  Do not use to draft issues or PRs, configure CI, or publish a release.
compatibility: Requires Git and access to the target checkout.
metadata:
  author: nandahadymulya
---

# Git Workflow and Versioning

1. **Inspect the checkout.** Confirm the branch, upstream, worktree, and
   staged, unstaged, and untracked changes. Read the repository's Git
   conventions. Separate the requested changes from work already in progress.
2. **Choose the branch.** Use the project's agreed base and workflow. Fetch
   before comparing with a remote branch when access is available. Inspect
   divergence before deciding whether to fast-forward, merge, or rebase.
   Do not switch, overwrite, or stash unrelated work without agreement.
3. **Prepare one change per commit.** Stage only the intended paths or hunks.
   Inspect `git diff --cached` for unrelated changes, secrets, and generated
   files. Run the checks relevant to that change. If the index already contains
   unrelated edits, leave it intact and resolve ownership before committing.
4. **Verify the result.** Check the resulting branch and commit, the files
   changed, and what remains uncommitted. Report checks that did not run.
   A commit does not authorize pushing, merging, or rewriting shared history.

For more examples, read [Branch and commit checks](references/branch-and-commit.md).
If the repo uses Changesets and the change affects users, see
[Record release intent](references/changesets.md). That reference is optional;
the Git workflow does not require Changesets.
