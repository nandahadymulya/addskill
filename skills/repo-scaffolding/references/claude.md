# CLAUDE.md template

Use for Claude Code support. Keep shared instructions in the repository's
`AGENTS.md`. Use the [scaffold helper](../scripts/scaffold.sh) to create
`CLAUDE.md` as a relative symbolic link, not a copy or a regular file containing
the target name.

After writing `AGENTS.md`, use the installed skill's script path and pass the
intended repository root:

```sh
sh "<skill-directory>/scripts/scaffold.sh" claude "<repository-root>"
```

The helper leaves a correct link unchanged and refuses to overwrite other
entries. When staging the scaffold, check that Git records `CLAUDE.md` with mode
`120000`. If the target environment cannot preserve symlinks, report that
limitation instead of claiming the link was created.
