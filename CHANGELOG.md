# addskill

## 0.3.0

### Minor Changes

- b0143c1: Use object metadata for the marketplace owner and plugin entries, and allow
  optional contact fields in plugin author metadata. The new CLI still reads
  older catalogs. Upgrade the CLI before installing from a tag whose marketplace
  uses object entries.

<!-- markdownlint-disable-file MD024 -->

## 0.2.0

### Minor Changes

- 1fd5da3: Install from a manifest link with a client picker or a direct
  client
  shortcut. Review the plan and confirm before writing any skills.
- 684ad80: Select exact-version skills or domains in team manifests, then
  preview and
  install them by project-local names from a GitHub file URL or local manifest.
  No authoring toolchain or native marketplace is required.
- 9b09cf1: Install skills and domains from a stable release tag without
  looking up a
  commit SHA. Preview updates for an installed skill and apply them explicitly
  without overwriting local changes.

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
