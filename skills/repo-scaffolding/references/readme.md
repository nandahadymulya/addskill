# README.md template

For a product repo, use the centered header, one-paragraph introduction,
Why, Contributing, and Security. Put verified setup after Why only when
readers need it here. Minimal repos can use the title, introduction, and any
necessary setup without a centered header.

For public repos, add a logo or banner only if the asset exists, a license
badge only if the license exists, and a stars badge only for a public GitHub
repo. Link to Docs, Security, Citation, and Issues only when those destinations
exist and are appropriate. For private repos, omit public shields and issue
links; replace navigation with approved access-scoped links where useful.
Never include a Skills catalog by default.

~~~markdown
<div align="center">

![Project logo]({{logo-path}})

[![License: {{license-label}}]({{license-badge-url}})](LICENSE)
[![GitHub stars]({{stars-badge-url}})]({{stargazers-url}})

<p>
  <a href="./docs/">Docs</a> ·
  <a href="./SECURITY.md">Security</a> ·
  <a href="./CITATION.cff">Citation</a> ·
  <a href="{{issues-url}}">Issues</a>
</p>
</div>

# {{project-name}}

{{What the product does, who needs it, and where its scope ends.}}

## Why {{project-name}}

{{The problem and the design decision that makes this project worth using.}}

## Contributing

{{Approved public contribution invitation or private team workflow.}}
See [Contributing](CONTRIBUTING.md).

## Security

See [Security](SECURITY.md) for the verified reporting process.
~~~

If a destination cannot be verified, delete its row, label, and separator.
Do not publish a placeholder URL.
Delete the Contributing or Security section if its file is not selected.
