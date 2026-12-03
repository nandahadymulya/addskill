# addskill

## 0.1.0

### Minor Changes

- 472c1d5: Add project-local install targets for Gemini CLI, Cursor / Grok Build
  Agents Window, Grok Build Terminal UI, and Antigravity. Targets that read
  the same standard project directory share one skill installation.
- c8e0bff: Name the CLI executable `addskill` and provide consistent help
  across its commands.

  Add command help, a build version, and shell completion. Use `addskill validate`
  for manifest and skill checks.

- 67a7e20: Prepare one versioned AddSkill distribution for GitHub binaries, Homebrew,
  Cargo, and the npm launcher used by npx and bunx.
- 254a7e6: Install individual skills or domains from a pinned Git revision.
  Native Claude and Codex marketplace catalogs are no longer shipped.
- a151b86: Prepare the first AddSkill release with portable skills and a versioned
  marketplace manifest.
- 0e57f7a: Keep PATH changes opt-in for the shell and Windows installers.
  Print manual setup guidance if the binary is not already on PATH.
- ca8dba8: Add portable workflows for engineering, documentation, audio, and career,
  plus product design engineering. Each domain is available independently
  from the AddSkill marketplace.
