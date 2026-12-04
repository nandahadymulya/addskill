# Changesets release flow

## Bump examples

- **Patch:** Fix an install command that rejects a valid existing input.
- **Minor:** Add a new opt-in command while preserving old invocations.
- **Major:** Remove a documented option or change its meaning incompatibly,
  unless the repository documents a different pre-1.0 policy.
- **No bump:** Correct a typo in contributor-only documentation when the
  repository does not require a release note for such a change.

Example changeset (replace the package name with its manifest name):

```markdown
---
"@example/cli": minor
---

Add a read-only preview for dependency updates. Existing install behavior
is unchanged.
```

## Versioning and publication

In a version-only Changesets Action setup, pending changesets on the base
branch result in a bot-created or updated version PR. That PR normally consumes
the pending files and updates versions and changelogs. Leave it open when
deferring a release; later changesets can accumulate there. A merge with no
pending changesets does not create a new version PR by itself.

If a version PR is missing, check for pending files on the configured base,
the workflow run and its logs, and permission for GitHub Actions to open PRs.
If the PR exists but can't merge, inspect checks and branch protection.
Version PR checks, creating a draft, and publication approval are separate
and depend on the target repo's configuration. Read that configuration
before assuming a tag, build, or publish happens automatically.

## References

- [Changesets: Getting Started](https://changesets.dev/guide/getting-started):
  supported tooling, adding a changeset, and the basic versioning flow.
- [Changesets GitHub Action](https://github.com/changesets/action):
  the automated version PR and optional publishing workflow.
