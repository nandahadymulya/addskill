# README.md template

Default to a left-aligned README written in Markdown. Use the full product
outline for a product repo; for minimal repos, keep only the title,
introduction, and any verified setup readers need.

## Default layout

Start with the title and introduction. Add logo, badges, or navigation only
when they help the reader. For private repos, use approved access-scoped links
and omit public shields and public issue links. For local repos, omit hosted
links and badges. Do not add a skill catalog by default.

~~~markdown
# {{project-name}}

{{What the project does, who uses it, and where its scope ends.}}

## Why {{project-name}}

{{The problem and the design decision that makes this project worth using.}}

## Contributing

{{Approved public contribution invitation or private team workflow.}}
See [Contributing](CONTRIBUTING.md).

## Security

See [Security](SECURITY.md) for the reporting process.
~~~

Omit sections for files not selected. Add verified setup after Why only when
useful. If a link or badge cannot be verified, delete it and its separator.
Do not publish placeholder URLs.

## Optional centered header

Use this only for a public product repo with a verified logo or banner and
a README intended as a public landing page. Put the header before the title.
Keep the title and all body sections outside the wrapper, left-aligned. Use
Markdown inside the wrapper; keep the blank lines so GitHub renders it.

~~~markdown
<div align="center">

![Project logo]({{logo-path}})

[![License: {{license-label}}]({{license-badge-url}})](LICENSE)
[![GitHub stars]({{stars-badge-url}})]({{stargazers-url}})

[Docs](./docs/) · [Security](./SECURITY.md) · [Citation](./CITATION.cff) · [Issues]({{issues-url}})

</div>
~~~

Keep the license badge only if the approved license exists, and the stars
badge only for a verified public GitHub repository. Keep navigation only for
destinations that exist. In a left-aligned README, reuse any applicable
Markdown lines without the wrapper.
