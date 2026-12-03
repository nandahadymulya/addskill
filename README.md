<!-- markdownlint-disable-file MD041 -->
<!-- markdownlint-disable MD033 -->
<div align="center">
  <img src="./banner.svg" alt="Skillkit" width="160"/>

  [![Visibility](https://img.shields.io/badge/visibility-public-black?style=flat&colorA=000000&colorB=000000)](#skillkit)
  [![Format](https://img.shields.io/badge/format-Agent%20Skills-black?style=flat&colorA=000000&colorB=000000)](https://agentskills.io/specification)

  <p>
    <a href="./docs/skills-spec.md">Spec</a>
    ·
    <a href="#why-skillkit">Why Skillkit</a>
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
