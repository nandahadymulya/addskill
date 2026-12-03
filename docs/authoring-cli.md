# Skillkit authoring CLI

The Rust crate lives in [`cli/`](../cli/) and builds the `addskill` binary.
For end-user installation, see
the [marketplace guide](marketplace.md). The authoring commands require a
trusted Skillkit checkout because `validate` runs the workspace scripts.
For CLI syntax and completion, see the
[CLI cheatsheet](cli-cheatsheet.md).

## Requirements

- Rust and Cargo 1.85 or newer.
- Bun 1.4.5 or newer to run the manifest validator.
- pnpm for dev dependencies. CI uses Node.js 24 to run pnpm.
- Ruby 3.1 or newer for the skill validator used by `validate`.

## Create and check a skill

From the repository root, install authoring dependencies and scaffold a skill:

```sh
pnpm install --frozen-lockfile --ignore-scripts
cargo run --manifest-path cli/Cargo.toml --locked -- \
  init skill my-skill --domain knowledge
```

The domain must already exist. Omit `--domain` to use `tooling`. Edit the
generated `SKILL.md` description and instructions before publishing.
The command rejects duplicate names and does not overwrite existing files.

## Run repository checks

```sh
cargo run --manifest-path cli/Cargo.toml --locked -- validate
pnpm run test:marketplace
ruby tests/validate-skills-test.rb
cargo test --manifest-path cli/Cargo.toml --locked
```

`validate` validates the root marketplace, domain manifests, and portable
skills without generating client catalogs or rewriting files. The Bun,
Ruby, and Rust tests cover the manifest checks, skill rules, and CLI.
