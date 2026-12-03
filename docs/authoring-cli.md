# AddSkill authoring CLI

The Rust crate lives in [`cli/`](../cli/) and builds the `addskill` binary.
For end-user installation, see
the [installation guide](install.md). The authoring commands require a
trusted AddSkill checkout because `validate` runs the workspace scripts.
For CLI syntax and completion, see the
[CLI cheatsheet](cli-cheatsheet.md).

Set up the [maintainer toolchain](../cli/README.md#maintainer-toolchain) first.

## Create and check a skill

From the repository root, install authoring dependencies and scaffold a skill:

```sh
bun install --frozen-lockfile --ignore-scripts
cargo run --manifest-path cli/Cargo.toml --locked -- \
  init skill my-skill --domain knowledge
```

The domain must already exist. Omit `--domain` to use `tooling`. Edit the
generated `SKILL.md` description and instructions before publishing.
The command rejects duplicate names and does not overwrite existing files.

## Run repository checks

```sh
cargo run --manifest-path cli/Cargo.toml --locked -- validate
bun run test:marketplace
bun run test:skills
cargo test --manifest-path cli/Cargo.toml --locked
```

`validate` validates the root marketplace, domain manifests, and portable
skills without generating client catalogs or rewriting files. The Bun and Rust
tests cover the manifest checks, skill rules, and CLI.
