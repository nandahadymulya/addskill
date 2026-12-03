# CLAUDE.md template

Use for Claude Code support. Keep shared instructions in the repository's
`AGENTS.md`. Scaffold `CLAUDE.md` as a relative symbolic link to that file, not
as a copy or a regular file containing the target name.

From the repository root, after creating `AGENTS.md`:

```sh
test -f AGENTS.md &&
  test ! -e CLAUDE.md && test ! -L CLAUDE.md &&
  ln -s AGENTS.md CLAUDE.md
```

Verify that `readlink CLAUDE.md` returns `AGENTS.md` and that Git stages the
link with mode `120000`. Preserve an existing `CLAUDE.md`. If the target
environment cannot preserve symlinks, report that limitation instead of
claiming the link was created.
