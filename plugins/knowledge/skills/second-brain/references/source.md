# Source record template

Use one Markdown record per distinct capture. Store it in the source
directory designated by the consuming project, using
`YYYY-MM-DD-short-title.md` if no local naming rule exists. Use the capture
date. Add a short revision suffix to disambiguate captures.

- Use a URL, a repository and commit/path, or a document or handoff ID for
  **Origin**. Use a stable reference the owner can verify. Do not invent a URL
  for a private source.
- Record the version, commit, document date, or `unknown` as **Source
  revision**. Two records with the same origin and `unknown` can hold
  different evidence. **Captured** is the actual capture date in `YYYY-MM-DD`.
- In **Evidence**, keep the exact authorized excerpt in a plain-text fence, or
  use a stable locator when the material should stay in its original system. If
  the evidence contains fences, use a longer enclosing fence. Put conclusions in
  the wiki, not here.

## Copy this record

~~~markdown
# <Source title>

- **Origin:** <URL, repository/path, or document or handoff ID>
- **Source revision:** <commit, version, document date, or unknown>
- **Captured:** <YYYY-MM-DD>

## Evidence

```text
<Verbatim authorized excerpt; or omit this fence and give a stable section locator.>
```
~~~
