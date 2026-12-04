# Releasing AddSkill

AddSkill ships one version across the CLI and domain manifests. The private
root `package.json` and Changesets control the version. Individual skills
do not have release versions.

## Record a change

From the repository root with [maintainer tools installed](../cli/README.md):

```sh
bun install --frozen-lockfile --ignore-scripts
bun run changeset
```

See the [upstream Changesets setup guide](https://changesets.dev/guide/getting-started).
AddSkill keeps Bun for this checkout and tests its versioning commands with
the pinned Bun toolchain. Upstream does not list Bun as a supported runtime.

Choose the bump for `addskill`: patch for a fix, minor for a capability.
Call out breaking changes in the note. Skip changesets for internal changes
that have no consumer impact.

## Decide when to release

On `main`, **Version** (`version.yml`) uses Changesets to open or update one
`chore: release AddSkill` PR. Leave it open until ready to release. Changesets
collects pending notes and runs `bun run version` to update the changelog,
domain manifests, Cargo manifest and lockfile, and CLI cheatsheet. Do not bump
them independently. `0.0.0` is the unreleased setup baseline.

### One-time GitHub setup

In **Settings → Actions → General → Workflow permissions**, enable
**Allow GitHub Actions to create and approve pull requests**. Version uses
that setting only to create or update the PR; it does not approve or merge it.
Keep the default token read-only and keep branch protection on `main`.
GitHub can require **Approve and run workflows** on a PR opened or updated by
`GITHUB_TOKEN`. That starts PR checks only; it does not approve publication.

To prepare a release PR manually if Version is unavailable, start a
`release/vX.Y.Z` branch from updated `main`, install maintainer dependencies,
run `cargo fetch --manifest-path cli/Cargo.toml --locked` and
`bun run version`, then open a PR containing the generated changes.

## Build and release

After the release PR passes checks and a maintainer merges it:

1. **Tag** (`tag.yml`) requires a stable version increase on `main` from a
   merged same-repository Changesets PR or a manual `release/vX.Y.Z` PR. It
   verifies the synchronized versions, tags that commit, and starts **Build**.
   An unchanged version does not trigger a release build.
2. **Build** (`build.yml`) tests each platform and stages the universal macOS
   binary, both Linux binaries, Windows x64 ZIP, installers, Homebrew formula,
   and npm tarball.
3. After the matching release Build succeeds, **Release** (`release.yml`)
   checks the exact tag, run, and assets, creates a GitHub draft, and waits
   at `github-release`. Inspect the draft, then choose
   **Review deployments → Approve and deploy** in the Release run. The final
   job rechecks the draft and its assets before publishing.

The `github-release` environment must require a maintainer reviewer. Restrict
deployments to protected branches; the release workflow only runs on `main`.
For a solo maintainer, leave **Prevent self-review** off so the maintainer can
approve a run they started. Keep the `npm` environment separate. If the draft
or tag changed while waiting, stop and investigate before retrying.

If automatic preparation fails, inspect the **Tag** run first. Rerunning
reuses a matching tag and an existing Build run instead of creating them
again. It never moves a tag. If a Build failed, rerun its failed jobs.
For manual recovery, work from the verified release commit while it is
still the tip of `main`: use `bun run release:tag`, push only the reviewed
tag, and dispatch **Build** if there is no matching run. An unlabelled manual
Build does not start Release. Dispatch **Release** with the verified tag and
successful Build run ID; select `create_draft` to request approval, or leave it
off to verify only. If `main` moved, stop and inspect the commits; do not move
a tag to a newer one.

A push, tag, or merge never publishes packages. The **CI** workflow
(`ci.yml`) checks the repository independently of the release.

## Distribute packages

Publish the GitHub Release before enabling other install channels. The same
release serves the prebuilt binaries, shell installer, formula, and npm
launcher tarball.

- **Homebrew:** copy `addskill.rb` from the release to the maintainer-owned
  tap and test it there. The formula installs a prebuilt binary by checksum.
- **npm:** publish the verified `addskill-<version>.tgz` to npmjs.org, not the
  private workspace package. That one package serves both `npx` and `bunx`.
  GitHub Packages is not used for the public launcher.
- **Cargo:** the crate is a source-build path for maintainers. A crates.io
  publish is optional and manual, not a prerequisite for user installation.

**Publish** (`publish.yml`) defaults to verifying the npm tarball on an
already-public release. Enable trusted publishing on npm for this repository,
`publish.yml`, and the `npm` environment. Set environment protection on GitHub
before enabling `publish_npm`. If the initial package is not yet registered
and trusted publishing cannot be configured, bootstrap it manually from the
verified tarball with the maintainer's npm account.

The public npm tarball contains a small launcher, not binaries or skills.
Test public install commands before marking those channels as available in
the [install guide](install.md). Do not use `changeset publish` or publish
the private root package.
