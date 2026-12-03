# Repository scaffolding profile

These are Skillkit's defaults for a new repository, not requirements imposed
by Git or by a host. Follow stricter owner or organization policy.

## Input

- Local: name, purpose, destination, and authorization to initialize it.
- Hosted: additionally resolve the host, owner namespace, and visibility.
  Public and private are both supported. Unspecified visibility does not
  authorize remote creation.
- Agent-ready: use when the user requests agent participation or explicitly
  asks for repository instructions or Claude Code support.

## Required files

- [README.md](readme.md): required for every scaffold.
- [AGENTS.md](agents.md) and [CONSTRAINTS.md](constraints.md): required for an
  agent-ready scaffold, regardless of visibility.
- [NOTICE](notice.md): required when applicable terms call for a NOTICE file.
  Preserve required notices in the prescribed form and location.
- [SECURITY.md](security.md): required for public repositories under this
  profile, and for private repositories that handle sensitive data or have a
  required reporting process. Document only channels the owner has verified.

## Optional files

- [CONTRIBUTING.md](contributing.md): recommended for public or shared team
  repositories. Skip it for a solo repo unless it adds useful rules.
- [CLAUDE.md](claude.md): include for Claude Code support as a relative
  symbolic link to the root `AGENTS.md`. Do not duplicate the instructions.
- [LICENSE](license.md): include when the rights holder selects a license.
  Public visibility does not create a license.
- Git ignore rules: include only for the stack in use. Add CI, code owners,
  branch protections, and deployment files only when scoped.

## Verify

Check that every required file is present and populated, local links resolve,
required notices are preserved, public content is safe to publish, and hosted
settings match what the user
authorized. Report exceptions; do not mark a missing requirement as satisfied.
