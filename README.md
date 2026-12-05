<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">

  ![AddSkill logo](./assets/logo.png)

  [![Latest release](https://img.shields.io/github/v/release/nandahadymulya/addskills?label=release&style=flat-square&labelColor=252C36&color=426797)](https://github.com/nandahadymulya/addskills/releases/latest)
  [![Release downloads](https://img.shields.io/github/downloads/nandahadymulya/addskills/total?label=downloads&style=flat-square&labelColor=252C36&color=426797)](https://github.com/nandahadymulya/addskills/releases)
  [![License: MIT](https://img.shields.io/badge/License-MIT-426797?style=flat-square&labelColor=252C36)](LICENSE)
  [![Privacy policy](https://img.shields.io/badge/Privacy-Policy-426797?style=flat-square&labelColor=252C36)](PRIVACY.md)

  <p>
    <a href="./docs/install.md">Install</a>
    ·
    <a href="./docs/clients.md">Clients</a>
    ·
    <a href="./docs/marketplace.md">Marketplace</a>
    ·
    <a href="./docs/skill-anatomy.md">Skill Anatomy</a>
  </p>
</div>
<!-- markdownlint-enable MD033 -->

# AddSkill

Install portable Agent Skills across AI coding clients. The collection covers
software engineering, agentic systems, design, documentation, and other work.
AddSkill is a Rust CLI for installing one skill or an entire domain in your
project.

## Quickstart

On macOS or Linux, download the latest installer. Review it before running it.

```sh
curl -fsSLO https://github.com/nandahadymulya/addskills/releases/latest/download/install.sh
sh install.sh
```

See the [installation guide](docs/install.md) for Windows, PATH setup, or a
specific version. Prebuilt binaries don't need Rust or Cargo.

You'll need **Git** to install skills. See the [marketplace guide](docs/marketplace.md)
for commands supported by your CLI version, or the [CLI cheatsheet](docs/cli-cheatsheet.md)
for shell completion. AddSkill keeps each skill's supporting files together
and does not execute them.

## Repository layout

- [`marketplace.json`](marketplace.json): the list of installable domains
- [`plugins/`](plugins/): domain manifests and reusable skill packages
- [`schemas/`](schemas/): JSON schemas for the marketplace and domain manifests
- [`cli/`](cli/README.md): Rust CLI implementation and maintainer setup
- [`scripts/`](scripts/): validation and release helpers
- [`docs/`](docs/): [plugin framework](docs/plugin-framework.md),
  [skill anatomy](docs/skill-anatomy.md), and [authoring CLI](docs/authoring-cli.md)

### Manifest anatomy

- [`marketplace.json`](marketplace.json) identifies the collection with
  `owner` and lists installable plugins as `{name, source}` entries.
- Each [`plugin.json`](plugins/knowledge/plugin.json) identifies a domain with
  `author`, its version, and optional team dependencies. Its `skills/` folder
  contains the portable skill packages.

The marketplace's `owner.url` and each plugin's `author.url` point to
`https://addskills.nandahadymulya.com`, the planned project website.
See the [manifest reference](docs/plugin-framework.md) for details.

## Team marketplaces

Use the [AddSkills marketplace format](docs/plugin-framework.md) for team
catalogs. A [team manifest](docs/team-skills.md) can select shared skills
or domains by version and give them project-local names.
With AddSkill v0.2.0 or later, run `addskill '<manifest URL>'` to pick
clients or `addskill to claude '<manifest URL>'` to skip the picker.

## Contributing

Read [Contributing](CONTRIBUTING.md) before opening a pull request.

- Follow the [skill anatomy](docs/skill-anatomy.md).
- Keep proposals within the [repository constraints](CONSTRAINTS.md).
- Maintainers: see the [release guide](docs/releasing.md#build-and-release)
  for approving GitHub releases.

## Security

See [Security](SECURITY.md) for disclosure.
AddSkill is available under the [MIT License](LICENSE).
