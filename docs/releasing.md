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

Choose the bump for `addskill`: patch for a fix, minor for a capability.
Call out breaking changes in the note. Skip changesets for internal changes
that have no consumer impact.

## Prepare the version

From a clean, updated `main`, create a release branch and run:

```sh
bun install --frozen-lockfile --ignore-scripts
cargo fetch --manifest-path cli/Cargo.toml --locked
bun run version
bun run check:marketplace
bun run check:cli-version
bun run check:skills
cargo run --manifest-path cli/Cargo.toml --locked -- --version
```

Open a PR with the version and changelog. The command also updates the domain
manifests, Cargo manifest and lockfile, and CLI cheatsheet. Do not bump them
independently. `0.0.0` is the unreleased setup baseline.

## Build and release

After the release PR is reviewed and merged:

1. **Tag** (`tag.yml`) checks for a version increase from a same-repository
   release PR named `release/vX.Y.Z` merged to `main`. It verifies the
   synchronized versions and creates `vX.Y.Z` at that merge commit.
   An unchanged version does not trigger a release build.
2. **Tag** starts **Build** (`build.yml`) on `main` at that exact commit.
   Build tests each platform and stages one universal macOS binary, two Linux
   binaries, Windows x64 ZIP, matching shell and PowerShell installers, a
   Homebrew formula, and one npm tarball.
3. Run **Release** (`release.yml`) on `main` with the tag and the successful
   Build run ID. It verifies that the tag and run match, checks the package
   and formula, and generates `SHA256SUMS`. By default it only verifies.
4. To publish on GitHub, enable `create_draft` when you dispatch **Release**.
   The workflow verifies the build, creates the draft, then waits for the
   `github-release` environment. Inspect the draft and its assets. In the
   workflow run, select **Review deployments**, then **Approve and deploy**.
   The final job rechecks the tag and draft assets, then publishes to GitHub.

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
tag, and dispatch **Build** if there is no matching run. If `main` moved,
stop and inspect the commits; do not rebuild or move a tag to a newer one.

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
