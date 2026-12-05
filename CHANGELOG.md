# addskill

## 0.5.0

### Minor Changes

- ce5531b: Add an agent engineering skill for agentic system architecture, evaluation, and security.

### Patch Changes

- 043a8f0: Correct the agent engineering reference links and qualify a long-range forecast.

## 0.4.3

### Patch Changes

- 9cb3e01: `code-engineering`, `git-workflow-and-versioning`, and `technical-writing` name
  more of the requests they should load on: a small scoped bug fix, moving a
  commit or checking whether a branch is in sync, and marking a documented
  command verified.

## 0.4.2

### Patch Changes

- cf8a0e0: More skills now report what is proven and what is still open.
  `sound-engineering` gives a Pass, Fail, or Inconclusive verdict.
  `second-brain` keeps changed evidence apart when a source has no revision.
  `testing`, `cloud-engineering`, `code-engineering`,
  `git-workflow-and-versioning`, `github-workflow`, `version-audit`,
  `technical-writing`, and `design-engineering` state which checks ran and which
  claims remain unverified. `repo-scaffolding` can create a regular `CLAUDE.md`
  import for checkouts without symlinks; the symlink stays the default.
- d11e2ed: `design-engineering` no longer marks a design ready from a prototype alone. It
  records the status the evidence supports and lists the missing states and
  checks.
- d5fc7bb: The career skills now say what is ready and what is unproven.
  `job-application` marks required items ready or blocked and treats an unclear
  submission result as unconfirmed. `job-search` lists unconfirmed openings
  separately. `resume` keeps unsupported claims out of ready-to-use text and
  reports which export checks ran.
- 515cce4: `job-application` now also triggers on requests to check, submit, or resend a job
  application, including one with a blank required answer or an unclear earlier
  submission.

## 0.4.1

### Patch Changes

- 096d7b0: The Homebrew formula can install again. Its install step called `OS.macos?`,
  which Homebrew does not define.
- c8836f5: The `visual-design` and `skill-authoring` descriptions now say when not to use
  them. Skill validation now reports an unclosed code fence or HTML comment in a
  skill or its references, and keeps checking the lines after it.

## 0.4.0

### Minor Changes

- 6bb205f: Rename the Engineering skill `ci-cd` to `cicd-and-automation`. Update
  install commands and manifest selectors that use the old name when moving
  to this release. Versions pinned to the old catalog are unchanged.
- 786819a: Add a version-audit skill for checking dependency, runtime, CLI, and CI action
  versions against upstream sources and repository constraints.
- 4d0590f: Let `addskill update` update skills installed by `addskill sync`, keeping their alias and Claude Code `user-invocable` setting. `addskill install` now ships the repository license under `licenses/addskill/`, as `sync` does. Skills synced by earlier releases have no install record and must be synced again. Earlier releases cannot update skills installed or updated by this one.
- c0a1fb0: Add the portable `git-workflow-and-versioning` skill for branches, focused commits, and
  synchronization. Includes an optional Changesets guide for recording
  release intent.

### Patch Changes

- 6553c1d: Clarify visual asset handoffs and make skill authoring easier to discover for test evidence reviews. Report package validation, automatic selection, and output comparisons separately.
- afec8bf: Give all AddSkill packages the same six section headings. Skill validation
  rejects missing, renamed, repeated, extra, or misordered level-2 headings,
  and `addskill init skill` generates the required structure. The CI/CD and
  Automation skill records expected and observed routing outcomes per event
  and identifies the evidence needed to verify deployment approvals.
- 55bb47d: Describe what users can do with AddSkill in the marketplace and in the career, design, documentation, engineering, and tooling domains.
- d81996e: `addskill validate` now rejects catalogs that cannot be installed, using the
  same rules as `install`, `update`, and `sync`, and lists every problem with its
  path. It reads the working directory as Git would commit it, so it needs a Git
  checkout. Skills can no longer be named `domain` or `help`.
- c7b3250: `addskill sync` now checks the whole team manifest before fetching anything and
  lists every problem with the position of the dependency. The plugin schema now
  rejects what `sync` already rejected: empty or more than 64 `dependencies`,
  domain names over 55 characters, and marketplaces other than `addskill`.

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
