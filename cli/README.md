# AddSkill CLI

This crate builds the `addskill` executable. End users start with the
[installation guide](../docs/install.md); released binaries do not require a
Rust toolchain.

## Build from source

You'll need Git, Rust, and Cargo. The minimum Rust version is declared in
[`Cargo.toml`](Cargo.toml).

From the repository root, build and check the local binary:

```sh
cargo build --manifest-path cli/Cargo.toml --release --locked
./cli/target/release/addskill --version
```

To install an unreleased build into Cargo's bin directory, use a reviewed
commit:

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
cargo install --git https://github.com/nandahadymulya/addskills.git \
  --rev "$rev" --locked addskill
addskill --version
```

For an older commit, use the package name found in that commit's
`cli/Cargo.toml`. The executable is `addskill`.

## Maintainer toolchain

Install the Bun version pinned in the root [`package.json`](../package.json).
Bun is used for repository validation, not for installing released skills.

```sh
bun install --frozen-lockfile --ignore-scripts
cargo fmt --manifest-path cli/Cargo.toml --check
cargo test --manifest-path cli/Cargo.toml --locked
sh tests/distribution.sh
```

See the [authoring guide](../docs/authoring-cli.md) for repository validation
and the [release guide](../docs/releasing.md#build-and-release) for staging
release binaries and approving their publication in GitHub Actions.
