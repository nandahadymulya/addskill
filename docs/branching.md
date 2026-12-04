# Branching

Use release branching plus [Conventional Branch 1.1.0](https://conventionalbranch.org/#branch-naming-prefixes) while an older line is still supported and the next line is in active development.

- `main` is the trunk for the newest development line (v2).
- `release/v1.x` is the v1 maintenance branch until end of life. Cut it from the last v1 tag before v2 development starts. The `x` is part of the branch name.

Contributor branches use `<type>/<topic>` in lowercase, with hyphens between words. Dots are allowed. The purpose prefixes are `feat/`, `fix/`, `hotfix/`, `release/`, and `chore/`. Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). The commit type can be more specific than the branch prefix.

`release/vX.Y.Z` is the one-shot version pull request into `main`. It is not the maintenance line. The Changesets branch `changeset-release/main` is the same kind of version pull request. Leave both names as they are. See [Releasing](releasing.md).

Report a sensitive finding through [Security](../SECURITY.md) before opening a public branch.

The tag workflow accepts a version increase on `main` from `changeset-release/main` or `release/vX.Y.Z`. It does not tag a commit that exists only on `release/v1.x`. A v1 tag in the diagrams below waits until that workflow accepts the maintenance line.

## Choose the base branch

```mermaid
flowchart TD
    Start(["New task or issue"]) --> Q1{"Target version?"}

    Q1 -->|"v2, active development"| Q2{"Change type?"}
    Q2 -->|"New feature"| B1["Checkout from: main<br/>Branch: feat/topic"]
    Q2 -->|"Ordinary bug"| B2["Checkout from: main<br/>Branch: fix/topic"]
    Q2 -->|"Critical bug on production v2"| B3["Checkout from: main or release/v2.x<br/>Branch: hotfix/topic"]
    Q2 -->|"Refactor, dependencies, or docs"| B4["Checkout from: main<br/>Branch: chore/topic"]

    B1 & B2 & B3 & B4 --> M_V2["Merge via PR to main"]
    M_V2 --> Q_Backport{"Also on v1, and critical?"}
    Q_Backport -->|"Yes"| CP_V1["Cherry-pick onto a new branch<br/>from release/v1.x<br/>Branch: hotfix/v1-topic"]
    Q_Backport -->|"No"| Done1(["Done"])

    Q1 -->|"v1, maintenance toward EOL"| Q3{"Change type?"}
    Q3 -->|"New feature"| Reject(["Reject. Send the work to v2.<br/>v1 is feature-frozen."])
    Q3 -->|"Ordinary bug"| B5["Checkout from: release/v1.x<br/>Branch: fix/v1-topic"]
    Q3 -->|"Critical or security bug"| B6["Checkout from: release/v1.x<br/>Branch: hotfix/v1-topic"]

    B5 & B6 --> M_V1["Merge via PR to release/v1.x<br/>Then tag v1.x.y"]
    M_V1 --> Q_Forward{"Still relevant on v2?"}
    Q_Forward -->|"Yes"| CP_V2["Cherry-pick onto a new branch<br/>from main<br/>Branch: fix/v2-port-topic"]
    Q_Forward -->|"No, old code only"| Done2(["Done"])
```

While v1 is security-only, skip the ordinary `fix/` path on that line. Reject the issue and send it to v2. See [When to keep patching v1](#when-to-keep-patching-v1).

## Parallel history

`main` and `release/v1.x` move in parallel. A patch moves between them by cherry-pick, so v2 features do not land on v1.

```mermaid
gitGraph
    commit id: "v1.0.0" tag: "v1.0.0"
    branch "release/v1.x"
    checkout main
    commit id: "start-v2-breaking"

    branch "feat/v2-new-ui"
    commit id: "wip-ui"
    checkout main
    merge "feat/v2-new-ui" id: "merge-ui"

    checkout "release/v1.x"
    branch "hotfix/v1-auth-leak"
    commit id: "fix-auth-leak"
    checkout "release/v1.x"
    merge "hotfix/v1-auth-leak" id: "merge-v1-fix" tag: "v1.0.1"

    checkout main
    branch "fix/v2-port-auth"
    cherry-pick id: "fix-auth-leak"
    checkout main
    merge "fix/v2-port-auth" id: "merge-port-v2"

    branch "chore/refactor-db"
    commit id: "refactor-query"
    checkout main
    merge "chore/refactor-db" id: "merge-refactor" tag: "v2.0.0"
```

## Prefixes and patches

### Refactor, docs, and CI

Conventional Branch has no `refactor/`, `docs/`, or `ci/` prefix. Those changes use `chore/` because a branch is deleted after merge, so the prefix list stays shorter than the commit-type list.

- Branch: `chore/refactor-payment-service`
- Commit: `refactor(payment): simplify retry logic`

Docs and CI follow the same split: branch `chore/latest-install` or `chore/release-approval`, commit `docs: …` or `ci: …`.

If the refactor is required before a new feature, do that work on the `feat/` branch. Do not add a `refactor/` prefix unless this document and the branch checker both list it. This repository does not.

### Ordinary fix and hotfix

`fix/` is a non-urgent bug. `hotfix/` is a production bug that must ship immediately, including a security fix.

- On v1, branch `fix/` from `release/v1.x` and merge it back there. Batch those fixes into one patch tag, such as `v1.2.1`.
- On v2, branch `fix/` from `main` and merge it to `main`. It ships on the next release.
- On v1, branch `hotfix/` from `release/v1.x`, or from the active production tag, and merge it to `release/v1.x`. Tag and deploy that patch immediately, such as `v1.2.2`.
- On v2, branch `hotfix/` from `main`, or from `release/v2.x` once that line is live. Tag and deploy that patch immediately.

### Moving a change between lines

Do not merge `main` into `release/v1.x`. v2 features and breaking changes would land on v1.

Do not merge `release/v1.x` into `main` once the two trees have diverged. The conflicts rewrite history that v2 does not want.

| Condition | Git action | What to do |
| --- | --- | --- |
| Same bug on v1 and v2, code still similar | `git cherry-pick` | Fix one line first. Prefer `main`, then backport to `release/v1.x`. If the v1 hotfix cannot wait, fix v1 first, then port it forward. Open a separate pull request for the cherry-pick so CI runs. |
| Same bug on v1 and v2, architecture has diverged | Re-implement | Do not force a cherry-pick through a large conflict. Open `fix/v1-…` and `fix/v2-…`, or `hotfix/v1-…` when it is urgent, and use the same issue number on both. |
| Feature that exists only on v2 | Stay on `main` | Do not merge or port it to `release/v1.x`. |
| Patch that exists only on v1 | Stay on `release/v1.x` | Do not port a workaround for an old library or pattern that v2 no longer uses. |

## When to keep patching v1

Use these five factors to decide whether a v1 issue is still worth a patch or the line should reach end of life.

1. Severity and security. Until the published end-of-life date, accept a security patch and a data-corruption bug. Reject a minor UI bug, a non-critical edge case, and a performance improvement. Send those to v2.
2. User adoption. Keep patching while most traffic or paying clients remain on v1. Stop when v1 users are a small minority, or when v1 revenue no longer covers the maintenance cost.
3. Maintenance cost. Cherry-picks, double testing, and a second CI pipeline get more expensive as the trees diverge. Announce end of life when that cost slows v2 delivery.
4. Dependency and runtime end of life. If v1 depends on a runtime, framework, or OS version that the vendor no longer updates, keeping the line is a security risk.
5. A named lifecycle, so the team and users know which work is still accepted.
   - Active support: accept `feat/`, `fix/`, and `hotfix/`.
   - Maintenance, then security-only: feature freeze. The security-only phase, which is the v1 phase in this strategy, accepts `hotfix/` only.
   - End of life: lock `release/v1.x` as read-only. Accept no further patches.
