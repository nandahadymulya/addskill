<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">

  ![AddSkill logo](./assets/logo.png)

  [![Latest release](https://img.shields.io/github/v/release/nandahadymulya/addskill?label=release&style=flat-square&labelColor=252C36&color=426797)](https://github.com/nandahadymulya/addskill/releases/latest)
  [![Release downloads](https://img.shields.io/github/downloads/nandahadymulya/addskill/total?label=downloads&style=flat-square&labelColor=252C36&color=426797)](https://github.com/nandahadymulya/addskill/releases)
  [![License: MIT](https://img.shields.io/badge/License-MIT-426797?style=flat-square&labelColor=252C36)](LICENSE)
  [![Privacy policy](https://img.shields.io/badge/Privacy-Policy-426797?style=flat-square&labelColor=252C36)](PRIVACY.md)

  <p>
    <a href="./docs/install.md">Install</a>
    ·
    <a href="./docs/clients.md">Clients</a>
    ·
    <a href="./docs/marketplace.md">Marketplace</a>
    ·
    <a href="./docs/skills-spec.md">Skill Specification</a>
  </p>
</div>
<!-- markdownlint-enable MD033 -->

# AddSkill

Install portable Agent Skills across AI coding clients. AddSkill is a Rust
CLI for installing one skill or an entire domain in your project.

## Get started

[Install AddSkill](docs/install.md) using the prebuilt binaries for macOS,
Linux, or Windows from [GitHub Releases](https://github.com/nandahadymulya/addskill/releases).

You'll need **Git** to install skills. From your project's root, install
one skill or a domain using a reviewed AddSkill commit:

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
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
- [`cli/`](cli/README.md): Rust CLI implementation and maintainer setup
- [`scripts/`](scripts/): validation and release helpers
- [`docs/`](docs/): [plugin framework](docs/plugin-framework.md),
  [skill spec](docs/skills-spec.md), and [authoring CLI](docs/authoring-cli.md)

## Team marketplaces

Use the [AddSkills marketplace format](docs/plugin-framework.md) for team
catalogs. A [team manifest](docs/team-skills.md) can select shared skills
or domains by version and give them project-local names.

## Contributing

Read [Contributing](CONTRIBUTING.md) before opening a pull request.

- Follow the [skill specification](docs/skills-spec.md).
- Keep proposals within the [repository constraints](CONSTRAINTS.md).
- Maintainers: see the [release guide](docs/releasing.md#build-and-release)
  for approving GitHub releases.

## Security

See [Security](SECURITY.md) for disclosure.
AddSkill is available under the [MIT License](LICENSE).
