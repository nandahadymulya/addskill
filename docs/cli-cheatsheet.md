# addskill CLI cheatsheet

**CLI version:** `0.1.0` <!-- cli-version -->

Check your installed build before using these examples:

```sh
addskill --version
addskill --help
addskill install --help
addskill install domain --help
```

## Install or update the CLI

See [Install AddSkill](install.md) for user-facing install channels and the
pre-release source build link.

## Use skills in a project

Run from the project root. Replace `YOUR_REVIEWED_COMMIT_SHA` with the
complete Git SHA you want to install.

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
addskill install second-brain --client codex --rev "$rev"
addskill install domain engineering --client claude --rev "$rev"
```

See [client targets](clients.md) for each project's skills directory. The
result shows the client, installed paths, and pinned commit. An existing
skill directory is not overwritten. See the [marketplace guide](marketplace.md)
for domains, first-time setup, and upgrades.

## Install by tag or update a skill

These commands are not in the v0.1.0 binary. Use a build with
`addskill update --help`, and replace `vX.Y.Z` with a reviewed release tag:

```sh
addskill install second-brain --client codex --tag v0.1.0
addskill update second-brain --client codex --tag vX.Y.Z
addskill update second-brain --client codex --tag vX.Y.Z --apply
```

See [Update one skill](marketplace.md#update-one-skill) for legacy installs,
local changes, and local repositories.

## Install from a team manifest

Use a build that lists the `LINK` argument in `addskill --help`:

```sh
addskill '<GitHub plugin.json URL>'
addskill to claude '<GitHub plugin.json URL>'
```

Both preview the install and ask before writing. For non-interactive use,
see [team skills](team-skills.md#use-in-automation).

## Maintain AddSkill

Run from a trusted AddSkill checkout with authoring dependencies installed.

```sh
addskill init skill my-skill --domain knowledge
addskill validate
```

`validate` checks the marketplace, domain manifests, and portable skill
files. It never rewrites them. See the [authoring guide](authoring-cli.md)
for the full test commands.

## Shell completion

Completion covers commands, options, and known values such as client
names. Tab completion does not fetch skill names or commits.

**Bash:** enable it in the current shell:

```bash
source <(addskill completion bash)
```

**Zsh:** generate a file, then put its directory on `fpath` before
`compinit` in your shell configuration:

```zsh
mkdir -p ~/.zsh/completions
addskill completion zsh > ~/.zsh/completions/_addskill
```

**Fish:** put the completion file in the default user directory:

```fish
mkdir -p ~/.config/fish/completions
addskill completion fish > ~/.config/fish/completions/addskill.fish
```

Regenerate the completion script after upgrading the binary. Run
`addskill completion --help` for the full shell list.
