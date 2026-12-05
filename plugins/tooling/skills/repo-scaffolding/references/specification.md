# Repository scaffolding profile

These are AddSkill defaults. A project's approved policy takes precedence.
Choose depth and audience separately. A hosted repository is not necessarily
public, and a full product scaffold is not necessarily open source.

## Inputs

Resolve the name, purpose, destination, scope, and authorization to initialize.
For a hosted repository, also resolve the host, owner, visibility, and proposed
default branch. Confirm the actual settings after creation. For a local repo,
record the intended audience if known; do not imply a remote exists.

## File selection and precedence

1. Start with the requested profile. Use minimal for a small setup, agent-ready
   for repo-wide agent rules, and product for the full reference layout.
2. Add the requirements for the audience. A public repo needs
   [SECURITY.md](security.md) even when minimal. Private and local repos add
   it if they handle sensitive data or have a required reporting process.
   The product profile always includes it.
3. Add conditional files only when the condition below is met. Follow
   stricter approved policy regardless of profile or audience. If a required
   file conflicts with the requested scope, report the conflict and ask
   before publishing. Never infer a license from visibility.

Use the table for the baseline before conditional additions. The Local column
assumes no public audience was specified. For a local draft intended for later
public release, apply public content and file requirements but omit hosted
links and do not create a remote.

<!-- markdownlint-disable MD013 -->

| Profile | Local, audience unspecified | Hosted public | Hosted private |
| --- | --- | --- | --- |
| Minimal | README | README + Security | README |
| Agent-ready | README + Agents + Constraints | README + Agents + Constraints + Security | README + Agents + Constraints |
| Product | README + Agents + Constraints + Contributing + Security + applicable product docs | README + Agents + Constraints + Contributing + Security + applicable product docs | README + Agents + Constraints + Contributing + Security + applicable product docs |

<!-- markdownlint-enable MD013 -->

File references: [README](readme.md), [Agents](agents.md),
[Constraints](constraints.md), [Contributing](contributing.md),
[Security](security.md), and [product docs](docs.md).
Only open references for files in the resulting plan. A product repo needs
only docs that describe a real project surface.

Add [CLAUDE.md](claude.md) when Claude Code support is requested. The root
`AGENTS.md` must exist first and holds the shared rules. `CLAUDE.md` is a
relative symlink to it by default, including when symlink support is unknown.
Use a regular `@AGENTS.md` import only when the owner requires a checkout
without symlinks.

## Apply the audience

- **Public:** Include [SECURITY.md](security.md) under this profile and
  recommend [CONTRIBUTING.md](contributing.md) when open to contributions.
  Use public-safe examples and apply the link rules below. A public repository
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

## Verify links and missing inputs

Check local destinations against generated or existing files. A hosted URL
must be confirmed by the host or explicitly supplied and approved by the owner.
Use the verified host and repository identity to build a conventional URL only
when the destination exists and that feature is enabled. If the host cannot
be checked and the owner has not confirmed the destination, omit an optional
link, badge, or claim, including its separator. If required input is missing,
ask the owner, continue the unrelated local work, and report the blocked item.
Do not publish draft placeholders. When no reporting route is confirmed,
keep required `SECURITY.md` and state that no route is configured.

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
selected `CLAUDE.md` form and do not report a hosted setting before checking
it.
