# Install AddSkill

AddSkill is a Rust CLI for installing Skillkit skills. Installing the CLI does
not install any skills. Choose your client and pin a Git commit when you run
`addskill install`. That command needs Git, regardless of how you got the CLI.

## Available now: Cargo from GitHub

You'll need Rust 1.85 or newer, Cargo, and Git. Set `rev` to the full SHA of a
Skillkit commit you reviewed:

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
cargo install --git https://github.com/nandahadymulya/skillkit.git \
  --rev "$rev" --locked addskill
addskill --version
```

The package was named `skillkit` before the distribution change. If you're
pinning an older commit, use the crate name listed in that commit's
`cli/Cargo.toml`. The executable is `addskill` either way.

## After publication

These channels are staged, not live. Replace `X.Y.Z` with a version
published through the channel you're using. The Mac download is one universal
binary for Apple Silicon and Intel. glibc Linux has separate ARM64 and x64
downloads. Prebuilt installs don't need Rust.

### Homebrew

Best if you already use Homebrew and want it to manage upgrades. After the
maintainer's tap is live:

```sh
brew tap nandahadymulya/tap
brew install nandahadymulya/tap/addskill
```

The formula installs the binary and verifies its SHA-256 against the tap.

### crates.io

Best if you already have a Rust toolchain. Cargo builds the version you pin:

```sh
cargo install addskill --version X.Y.Z --locked
```

### npm: npx or bunx

Best for trying a command without installing AddSkill on your PATH. Choose
whichever package runner you already use. Both use the **same** npm package:

```sh
npx addskill@X.Y.Z --version
bunx addskill@X.Y.Z --version
```

The package contains a small shell launcher, no skills or bundled binaries.
It uses `curl` to fetch and verify the matching binary for each run.
Use Brew or the shell installer for a persistent local executable.

### Shell installer: curl

Download the installer from the matching [GitHub Release][releases], review
it, then run it. It verifies the downloaded binary and refuses to overwrite
an existing `addskill`.

```sh
version=X.Y.Z
curl -fLS -o addskill-install.sh \
  "https://github.com/nandahadymulya/skillkit/releases/download/v${version}/install.sh"
sh addskill-install.sh
```

The default destination is `~/.local/bin`. Add that directory to your
`PATH`, or pass a destination: `sh addskill-install.sh /path/to/bin`.

## Install a skill

Run from your project's root. Set `rev` to a reviewed Skillkit commit,
then choose a [supported client](clients.md):

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
addskill install second-brain --client codex --rev "$rev"
```

See the [CLI cheatsheet](cli-cheatsheet.md) for more commands and shell
completion. Bun and pnpm are only needed for working on the Skillkit repo.

[releases]: https://github.com/nandahadymulya/skillkit/releases
