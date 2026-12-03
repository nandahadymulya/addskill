# Install AddSkill

AddSkill is a Rust CLI for installing AddSkill skills. Installing the CLI does
not install any skills. Choose your client and pin a Git commit when you run
`addskill install`. That command needs Git, regardless of how you got the CLI.

## GitHub Releases

Use the [published release][releases] for your platform. The Mac download is
one universal binary for Apple Silicon and Intel. glibc Linux has separate
ARM64 and x64 downloads. Windows x64 has a ZIP and a PowerShell installer.
Prebuilt installations do not require Rust or Cargo.

### Shell installer: curl

Download the latest stable installer, review it, then run it. Use a clean
directory and continue only if the download succeeds. The installer checks
the binary checksum and refuses to overwrite an existing `addskill`.

```sh
curl -fsSLO https://github.com/nandahadymulya/addskill/releases/latest/download/install.sh
```

```sh
sh install.sh
```

If you've already reviewed the script or trust the release source, you can
stream the installer directly instead:

<!-- markdownlint-disable MD013 -->
```sh
curl -fsSL https://github.com/nandahadymulya/addskill/releases/latest/download/install.sh | sh
```
<!-- markdownlint-enable MD013 -->

The default destination is `~/.local/bin`. Add it to your `PATH` yourself
or opt in with `sh install.sh --add-to-path` instead of `sh install.sh`.
That option supports Bash and Zsh and does not edit symlinked shell profiles.
To choose a different destination, pass its path as the final argument.

### Windows x64

Download [`install.ps1`][windows-installer] and [`SHA256SUMS`][checksums]
from the latest [GitHub Release][latest].
In PowerShell, compare the installer's SHA-256 with the release entry before
running it:

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\install.ps1
Unblock-File -LiteralPath .\install.ps1
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\install.ps1
```

The installer checks the ZIP checksum and installs under
`%LOCALAPPDATA%\Programs\AddSkill`. It does not require admin or replace
an existing executable. To also update your user `PATH`, use this command
instead on first install:

```powershell
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File .\install.ps1 -AddToPath
```

Open a new terminal after changing your PATH, then run `addskill --version`.

If you prefer no script or your machine restricts scripts, verify and extract
`addskill-windows-x64.zip`, then add the extracted directory to your user
`PATH`. Install Git for Windows before fetching skills. The Homebrew, shell,
and npm launchers target macOS/Linux only.

### Install a specific version

Open [GitHub Releases][releases], choose the version you want, and download
its installer and `SHA256SUMS` from that release. Use the same platform
instructions above. For example, the macOS/Linux installer for v0.1.0 is:

```sh
curl -fsSLO https://github.com/nandahadymulya/addskill/releases/download/v0.1.0/install.sh
```

## Package managers

### Homebrew

The tap is not enabled yet. Once it is published:

```sh
brew tap nandahadymulya/tap
brew install nandahadymulya/tap/addskill
```

The formula installs the binary and verifies its SHA-256 against the tap.

### npm: npx or bunx

The npm package is not published yet. Once it is, both runners use the
same package without installing AddSkill permanently on your PATH:

```sh
npx addskill@X.Y.Z --version
bunx addskill@X.Y.Z --version
```

The package contains a small shell launcher, no skills or bundled binaries.
It uses `curl` to fetch and verify the matching binary for each run.
Use Brew or the shell installer for a persistent local executable.

For an unreleased version, see [Build from source](../cli/README.md#build-from-source).

## Install a skill

Run from your project's root. Set `rev` to a reviewed AddSkill commit,
then choose a [supported client](clients.md):

```sh
rev=YOUR_REVIEWED_COMMIT_SHA
addskill install second-brain --client codex --rev "$rev"
```

See the [CLI cheatsheet](cli-cheatsheet.md) for more commands and shell
completion.

[releases]: https://github.com/nandahadymulya/addskill/releases
[latest]: https://github.com/nandahadymulya/addskill/releases/latest
[windows-installer]: https://github.com/nandahadymulya/addskill/releases/latest/download/install.ps1
[checksums]: https://github.com/nandahadymulya/addskill/releases/latest/download/SHA256SUMS
