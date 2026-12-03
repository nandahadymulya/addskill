# Skillkit authoring CLI

The local Rust CLI is for people maintaining a Skillkit checkout. It is not
an installer for end users. Use it only in a trusted checkout: the check and
build commands run the workspace's existing scripts.

## Requirements

- Rust and Cargo 1.85 or newer.
- Node.js for marketplace build and checks. Skillkit CI uses Node.js 24.
- Ruby 3.1 or newer for the skill validator used by `check`.

No additional Rust crates or npm packages are needed to run these three
commands.

## Create a skill

From the repository root:

```sh
cargo run --locked -- init skill my-skill --domain knowledge
```

The domain must already exist. Omit `--domain` to use `tooling`. Edit the
generated `SKILL.md` description and instructions before publishing. The
command rejects duplicate names and does not overwrite an existing skill.

## Check and build

```sh
cargo run --locked -- check
cargo run --locked -- build --target codex
cargo run --locked -- build --target claude
cargo run --locked -- build
```

`check` reports catalog drift and runs the skill validator without rewriting
either. `build` regenerates both catalogs by default; `--target` limits writes
to the selected catalog. Review and commit generated catalogs normally.

The CLI delegates to the existing validator and adapter generator, so the
direct scripts and CLI use the same rules. The Cargo package is
development-only and not published to crates.io. Changesets still owns the
plugin collection's release version. For installing skills or plugins, see
the [marketplace guide](marketplace.md).
