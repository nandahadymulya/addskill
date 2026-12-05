# CLAUDE.md template

Use for Claude Code support. Keep shared instructions in the repository's
`AGENTS.md`. After writing it, run the [scaffold helper](../scripts/scaffold.sh)
from the installed skill and pass the intended repository root.

## Relative symlink (default)

Use this unless the owner requires a checkout without symlinks, including when
symlink support is unknown.

```sh
sh "<skill-directory>/scripts/scaffold.sh" claude "<repository-root>"
```

When staging, check that Git records `CLAUDE.md` with mode `120000`. A checkout
with `core.symlinks=false` turns the link into a text file holding only the
target name, which does not import the rules. If you find that, report it.

## Regular import (symlink-free checkouts)

Use this only for an explicit symlink-free requirement.

```sh
sh "<skill-directory>/scripts/scaffold.sh" claude-import "<repository-root>"
```

The file's first line is `@AGENTS.md`. Check that Git records it with mode
`100644` and that the line survives a fresh checkout with
`core.symlinks=false`.

## Existing entries

The helper leaves a valid entry unchanged and refuses to overwrite anything
else. Replacing one form with the other, or changing a custom `CLAUDE.md`,
needs the owner's authorization.

## References

- [Claude Code: share one file with other coding tools](https://code.claude.com/docs/en/memory#share-one-file-with-other-coding-tools)
