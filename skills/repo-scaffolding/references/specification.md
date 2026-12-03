# Repository scaffolding profile

These are Skillkit defaults. A project's approved policy takes precedence.
Choose depth and audience separately. A hosted repository is not necessarily
public, and a full product scaffold is not necessarily open source.

## Inputs

Resolve the name, purpose, destination, scope, and authorization to initialize.
For a hosted repository, also resolve the host, owner, visibility, and proposed
default branch. Confirm the actual settings after creation. For a local repo,
record the intended audience if known; do not imply a remote exists.

## Choose a profile

<!-- markdownlint-disable MD013 -->

| Profile | Use when | Base output |
| --- | --- | --- |
| Minimal | Small, local, or narrowly scoped setup | [README.md](readme.md), plus audience- and policy-required files below |
| Agent-ready | The owner wants repo rules or agent support | Minimal plus [AGENTS.md](agents.md) and [CONSTRAINTS.md](constraints.md) |
| Product | The owner requests a full product scaffold or the product-style reference layout | Agent-ready plus [CONTRIBUTING.md](contributing.md), [SECURITY.md](security.md), and relevant [product docs](docs.md) |

<!-- markdownlint-enable MD013 -->

Add [CLAUDE.md](claude.md) when Claude Code support is requested. It is a
symlink to the root `AGENTS.md`, which must exist first. Keep this rule even
when the source project's version uses a text import.

## Apply the audience

- **Public:** Include [SECURITY.md](security.md) under this profile and
  recommend [CONTRIBUTING.md](contributing.md) when open to contributions.
  Use public-safe examples and only verified public links. A public repository
  is not automatically open source or open to contributions. Do not publish
  private paths, endpoints, customer data, or team instructions.
- **Private:** Use access-scoped links and an approved internal workflow.
  Do not add public badges, contribution invitations, public issue links, or
  citation metadata by default. Include [SECURITY.md](security.md) when the
  profile requires it, or when the repo handles sensitive data or has a
  required reporting process. Private does not mean secrets can be committed.
- **Local or unknown:** Omit hosted links and claims. Preserve the applicable
  security and documentation requirements. Do not create or publish a remote
  without explicit authorization and a known visibility.

## Select conditional files

- [LICENSE](license.md): add only with a license chosen by the rights holder
  or required by existing policy. Use the canonical text.
- [NOTICE](notice.md): required whenever applicable terms require it, for any
  audience. Preserve exact text and placement when prescribed.
- [CITATION.cff](citation.md): add when the owner requests citation and supplies
  author information. Do not expose private author details or repository URLs.
- [CODE_OF_CONDUCT.md](code-of-conduct.md): add for an approved community or
  team conduct policy with a real reporting route, not as an empty default.
- Stack files, CI, code owners, branch rules, and deployment files: add only
  when in scope. Do not infer them from the profile or copy another repo's setup.

## Validate the result

Replace all placeholders; delete inapplicable sections and links. Check local
links from generated files, that every optional badge matches a real feature,
and that public output contains no private details. Check each listed gate
against the actual repo; label planned gates as non-blocking. Verify the
symlink when selected and do not report a hosted setting before checking it.
