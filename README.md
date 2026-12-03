<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">

  ![logo](./assets/logo.png)

  [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
  [![GitHub stars](https://img.shields.io/github/stars/nandahadymulya/skillkit?color=blue)](https://github.com/nandahadymulya/skillkit/stargazers)

  <p>
    <a href="#get-started">Start</a>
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

Skillkit is a shared home for reusable agent skills and the conventions used
to write them. Its CLI installs one skill or an entire domain.

## Get started

Use Cargo to install the CLI from a reviewed Skillkit Git commit. Replace
`YOUR_REVIEWED_COMMIT_SHA` with its full Git SHA:

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
cargo install --git https://github.com/nandahadymulya/skillkit.git \
  --rev "$rev" --locked skillkit
```

From your project's root, install a skill or switch `codex` to `claude`:

```sh
skillkit install second-brain --client codex --rev "$rev"
```

See the [marketplace guide](docs/marketplace.md) for available domains and
upgrade instructions. Install commands do not require a Skillkit checkout.

## Why Skillkit

Maintaining skills across repositories should not mean rewriting the same
conventions for every project. Skillkit keeps shared formats and reusable
workflows together. Each project keeps its own knowledge, permissions, and
approval rules.

## Contributing

Read [Contributing](CONTRIBUTING.md) before opening a pull request.

- Follow the [skill specification](docs/skills-spec.md).
- Keep proposals within the [repository constraints](CONSTRAINTS.md).

## Security

For disclosure and publication boundaries, see [Security](SECURITY.md).
Skillkit is available under the [MIT License](LICENSE).
