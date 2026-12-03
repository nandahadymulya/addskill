<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">

  ![logo](./logo.png)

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

Skillkit is a shared home for reusable agent skills and the conventions used to
write them. Each skill can be copied with its own supporting files.

## Get started

Clone Skillkit:

```sh
git clone https://github.com/nandahadymulya/skillkit.git
```

Pick a skill from [Skills](#skills). Copy its entire folder from `skillkit/skills/`
into your client's skill directory so its references and assets come with it.
For example, from a project next to the clone, copy a skill to `.agents/skills/`
if your client reads that directory:

```sh
mkdir -p .agents/skills
cp -R ../skillkit/skills/skill-authoring .agents/skills/
```

Pin the [source commit](docs/skills-spec.md#reuse-across-repositories) for a shared
project and review changes before updating the installed copy.

## Why Skillkit

Maintaining skills across repositories should not mean rewriting the same
conventions for every project. Skillkit keeps shared formats and reusable
workflows together. Each project keeps its own knowledge, permissions, and
approval rules.

## Skills

- **Brain:** [Second Brain](skills/second-brain/README.md) captures wiki
  sources and drafts updates from existing evidence.
- **Design:** [Visual Design](skills/visual-design/README.md) designs and
  reviews banners and icons.
- **Tooling:** [Repo Scaffolding](skills/repo-scaffolding/README.md) and
  [Skill Authoring](skills/skill-authoring/README.md).

## Contributing

Read [Contributing](CONTRIBUTING.md) before opening a pull request.

- Follow the [skill specification](docs/skills-spec.md).
- Keep proposals within the [repository constraints](CONSTRAINTS.md).

## Security

For disclosure and publication boundaries, see [Security](SECURITY.md).
Skillkit is available under the [MIT License](LICENSE).
