---
"addskill": patch
---

`addskill sync` now checks the whole team manifest before fetching anything and
lists every problem with the position of the dependency. The plugin schema now
rejects what `sync` already rejected: empty or more than 64 `dependencies`,
domain names over 55 characters, and marketplaces other than `addskill`.
