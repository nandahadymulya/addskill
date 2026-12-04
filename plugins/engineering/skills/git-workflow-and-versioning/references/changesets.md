# Record release intent with Changesets

Use this reference only if the target repository uses Changesets.

1. Read the repository's release policy, `.changeset/config.json`, and recent
   notes. Confirm the affected packages and how their versions are grouped.
2. Choose the bump by user impact and follow the project's pre-1.0 policy.
   A patch fixes existing behavior; a minor adds a compatible capability;
   a major changes a public contract. For internal-only changes, follow the
   repository's policy on omitting or adding an empty changeset.
3. Use the repo's package-manager command. Name the affected packages and
   explain what changes for users or what they need to migrate. Check the
   note against the staged diff.
4. If the repository delegates versioning to a version PR, do not manually
   bump manifests or edit generated changelogs. A version PR, tag, draft,
   and public release are separate states. Preserve all approval gates.

## References

- [Changesets: Getting Started](https://changesets.dev/guide/getting-started)
- [Changesets GitHub Action](https://github.com/changesets/action)
