<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">

  ![logo](./assets/logo.png)

  [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
  [![GitHub stars](https://img.shields.io/github/stars/nandahadymulya/skillkit?color=blue)](https://github.com/nandahadymulya/skillkit/stargazers)

  <p>
    <a href="#get-started">Start</a>
    ·
    <a href="./docs/marketplace.md">Marketplace</a>
    ·
    <a href="./docs/skills-spec.md">Spec</a>
    ·
    <a href="./CONTRIBUTING.md">Contributing</a>
    ·
    <a href="./SECURITY.md">Security</a>
  </p>
</div>
<!-- markdownlint-enable MD033 -->

# Skillkit

Skillkit is a portable Agent Skills collection with a versioned manifest
format and a Rust CLI called `addskill`. Install one skill or a whole domain
into a [supported client](docs/clients.md). Each install uses an explicit
Git commit.

## Get started

Install the CLI with Cargo and Git from a reviewed Skillkit commit.
Replace `YOUR_REVIEWED_COMMIT_SHA` with its full Git SHA:

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
cargo install --git https://github.com/nandahadymulya/skillkit.git \
  --rev "$rev" --locked skillkit
```

The Cargo package is still `skillkit`; it installs the `addskill` command.
From your project's root, install one skill or a domain. Use the same
`rev` value set above:

```sh
addskill install second-brain --client codex --rev "$rev"
addskill install domain engineering --client claude --rev "$rev"
```

See the [CLI cheatsheet](docs/cli-cheatsheet.md) for commands and shell
completion, or the [marketplace guide](docs/marketplace.md) for domains
and upgrades. The installer keeps supporting files with each skill,
does not run them, and refuses to overwrite existing skill directories.

## Repository layout

- [`marketplace.json`](marketplace.json): the list of installable domains
- [`plugins/`](plugins/): domain manifests and reusable skill packages
- [`schemas/`](schemas/): JSON schemas for the marketplace and domain manifests
- [`cli/`](cli/): Rust installer and authoring commands
- [`scripts/`](scripts/): validation and release helpers
- [`docs/`](docs/): [plugin framework](docs/plugin-framework.md),
  [skill spec](docs/skills-spec.md), and [authoring CLI](docs/authoring-cli.md)

## Contributing

Read [Contributing](CONTRIBUTING.md) before opening a pull request.

- Follow the [skill specification](docs/skills-spec.md).
- Keep proposals within the [repository constraints](CONSTRAINTS.md).

## Security

For disclosure and publication boundaries, see [Security](SECURITY.md).
Skillkit is available under the [MIT License](LICENSE).
