# AddSkill authoring CLI

The Rust crate lives in [`cli/`](../cli/) and builds the `addskill` binary.
For end-user installation, see
the [installation guide](install.md). The authoring commands require a
trusted AddSkill checkout because `validate` runs the workspace scripts. It also
needs Git and Bun.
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

`validate` checks that the catalog is [installable](../GLOSSARY.md) and runs the
marketplace and skill scripts, without generating client catalogs or rewriting
files. The installability check reads the working directory as Git would commit
it, so ignored files do not count, and lists every problem it finds. The same
[Rust module](../cli/src/catalog.rs) reads the catalog for `install`, `update`,
and `sync`; see [ADR 0001](adr/0001-installer-decides-installability.md). CI
runs this command from source, because an installed binary only knows the rules
of its own release. The Bun and Rust tests cover the manifest checks, skill
rules, and CLI.
