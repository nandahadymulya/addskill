# Skillkit authoring CLI

The Rust crate lives in [`cli/`](../cli/). For end-user installation, see
the [marketplace guide](marketplace.md). The authoring commands require a
trusted Skillkit checkout because `check` runs the workspace scripts.

## Requirements

- Rust and Cargo 1.85 or newer.
- Node.js and the dev dependencies from `npm ci --ignore-scripts`.
  Skillkit CI uses Node.js 24.
- Ruby 3.1 or newer for the skill validator used by `check`.

## Create and check a skill

From the repository root:

```sh
cargo run --manifest-path cli/Cargo.toml --locked -- \
  init skill my-skill --domain knowledge
cargo run --manifest-path cli/Cargo.toml --locked -- check
```

The domain must already exist. Omit `--domain` to use `tooling`. Edit the
generated `SKILL.md` description and instructions before publishing.
The command rejects duplicate names and does not overwrite existing files.

`check` validates the root marketplace, domain manifests, and portable
skills without generating client catalogs or rewriting files.
