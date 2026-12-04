# Branch and commit checks

- `git status --short --branch` shows the current branch and a compact view
  of working-tree and index changes.
- Inspect unstaged changes with `git diff` and staged changes with
  `git diff --cached`. Verify the staged diff before creating a commit.
- Fetch before comparing remote-tracking refs. Do not infer the merge or rebase
  strategy from the fetch alone; follow project policy and preserve shared
  history.
- One commit should have one reviewable purpose. If two changes need different
  review or rollback decisions, separate them where possible.

## References

- [Addy Osmani: Git Workflow and Versioning](https://github.com/addyosmani/agent-skills/blob/main/skills/git-workflow-and-versioning/SKILL.md)
- [Git: git-status](https://git-scm.com/docs/git-status)
- [Git: git-diff](https://git-scm.com/docs/git-diff)
- [Git: git-fetch](https://git-scm.com/docs/git-fetch)
