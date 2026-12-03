# Releasing Skillkit

Skillkit releases as one collection. The private root `package.json` is the
version source for the portable domain manifests.
Do not version individual skill directories or publish the tooling package to
npm. Changesets prepares the version and changelog; it does not publish here.

## Record a change

For a user-facing skill or plugin change, run:

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm run changeset
```

Choose the bump for the single `skillkit` package. Use patch for a fix, minor
for a capability, and call out breaking changes explicitly. Skip Changesets
for internal changes with no consumer impact. Review the generated note as
part of the feature pull request.

## Prepare a release

From a clean, updated `main`, create a release branch and run:

```sh
pnpm install --frozen-lockfile --ignore-scripts
cargo fetch --manifest-path cli/Cargo.toml --locked
pnpm run version
pnpm run check:marketplace
pnpm run check:cli-version
ruby scripts/validate-skills.rb
```

The version command synchronizes the domain manifests, CLI crate and
lockfile, and [cheatsheet version](cli-cheatsheet.md). Verify the build
reports the same version:

```sh
cargo run --manifest-path cli/Cargo.toml --locked -- --version
```

Open a release PR containing the version, changelog, lockfiles, and manifest
updates. Review the diff before merging. The initial pending changeset
prepares `0.1.0`; `0.0.0` is only the unreleased setup baseline.

## Tag and publish the GitHub release

After the release PR is merged and the maintainer authorizes publication,
update local `main` to match the reviewed GitHub commit. Run
`pnpm run release:tag` from the clean branch to create the local tag. Inspect
the tag target, push only that tag, and create the GitHub Release with the
matching changelog entry. Do not run `changeset publish` or `pnpm publish`.

GitHub Actions validates the source catalog and runs the CLI tests. It does
not open release PRs, push tags, or publish. The CLI can be installed from
the reviewed Git commit. The Cargo package is `skillkit` and the executable
is `addskill`. Crates.io and Homebrew releases are not enabled.
