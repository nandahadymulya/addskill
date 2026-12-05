---
"addskill": patch
---

`addskill validate` now rejects catalogs that cannot be installed, using the
same rules as `install`, `update`, and `sync`, and lists every problem with its
path. It reads the working directory as Git would commit it, so it needs a Git
checkout. Skills can no longer be named `domain` or `help`.
