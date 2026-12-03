# Releasing AddSkill

AddSkill releases as one collection. The private root `package.json` is the
version source for the portable domain manifests.
Do not version individual skill directories or publish the tooling package to
npm. Changesets prepares the version and changelog; it does not publish here.

## Record a change

For a user-facing skill or plugin change, run:

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm run changeset
```

Choose the bump for the single `addskill` package. Use patch for a fix, minor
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

## Stage CLI installers

Run **Stage CLI distribution** on the exact reviewed release commit. It
builds and tests ARM64 and x64 on native macOS and glibc Linux runners.
The staging job combines the two Mac builds into `addskill-darwin-universal`
and verifies both architectures. Only that Mac binary and the two Linux
binaries go into the staged release. Download `staged-cli-distribution`
from the run; nothing is published automatically.

| Output | Where it goes after approval |
| --- | --- |
| `release/addskill-*` and `release/install.sh` | Matching GitHub Release |
| `Formula/addskill.rb` | Maintainer-owned Homebrew tap |
| `packages/addskill-<version>.tgz` | npm; one package for npx and bunx |
| Crate `addskill` | crates.io from the reviewed release commit |

Publish the GitHub assets first, then verify the raw binaries and `install.sh`
are downloadable from that tag. With separate publication approval, publish
the staged npm tarball (not the private root package), add the formula to the
tap, and publish the crate using `cargo publish --manifest-path cli/Cargo.toml
--locked`. Re-check package-name availability before publishing.

The curl installer and npm launcher fetch only the matching binary from that
release and check an embedded SHA-256 before using it. The npm launcher uses
`sh` and `curl`; it fetches the binary per run and does not install it onto
your PATH. Neither package embeds skills. Installs via Cargo compile from source
instead. Git is still needed by `addskill install` to fetch the pinned skills.

Do not document registry commands as live until the corresponding channel has
been published and smoke-tested. Before first release, use the pinned Git
installation in [Build from source](../cli/README.md#build-from-source).
