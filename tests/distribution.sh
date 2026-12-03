#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
mkdir "$tmp/binaries" "$tmp/tools" "$tmp/project"
cat > "$tmp/binary" <<'BIN'
#!/bin/sh
printf 'stub:%s\n' "$*"
BIN
for target in darwin-universal linux-arm64 linux-x64; do
  cp "$tmp/binary" "$tmp/binaries/addskill-$target"
done
cp "$tmp/binary" "$tmp/binaries/addskill-windows-x64.zip"
bun cli/distribution/stage-windows.mjs "$tmp/binaries"
bun cli/distribution/stage.mjs "$tmp/binaries" "$tmp/dist"
test -f "$tmp/dist/release/addskill-darwin-universal"
test -f "$tmp/dist/release/addskill-windows-x64.zip"
test -f "$tmp/dist/release/install.ps1"
test ! -e "$tmp/dist/release/addskill-darwin-arm64"
test ! -e "$tmp/dist/release/addskill-darwin-x64"
# Both macOS architectures must pick the same assets in the installer and npm.
for entry in "$tmp/dist/release/install.sh" "$tmp/dist/npm/addskill"; do
  grep -F "Darwin:arm64|Darwin:x86_64) asset='addskill-darwin-universal'" "$entry" >/dev/null
done
test "$(grep -c '/addskill-darwin-universal"' "$tmp/dist/Formula/addskill.rb")" -eq 1

# Replace network access with a fixture, not the checksum or launcher.
cat > "$tmp/tools/curl" <<'CURL'
#!/bin/sh
set -eu
while [ "$1" != --output ]; do shift; done
case "$3" in
  https://github.com/nandahadymulya/addskill/releases/download/v*/addskill-*) ;;
  *) exit 2 ;;
esac
cp "$FIXTURE_BINARY" "$2"
CURL
chmod +x "$tmp/tools/curl"
export PATH="$tmp/tools:$PATH" FIXTURE_BINARY="$tmp/binary"
ruby -c "$tmp/dist/Formula/addskill.rb"
dest="$tmp/install path"
sh "$tmp/dist/release/install.sh" "$dest"
test "$("$dest/addskill" --version)" = 'stub:--version'
if sh "$tmp/dist/release/install.sh" "$dest"; then
  echo "Installer overwrote an existing binary" >&2
  exit 1
fi
test "$("$dest/addskill" --version)" = 'stub:--version'
printf 'modified binary\n' > "$tmp/invalid"
if FIXTURE_BINARY="$tmp/invalid" sh "$tmp/dist/release/install.sh" "$tmp/rejected"; then
  echo "Installer accepted a tampered binary" >&2
  exit 1
fi
test ! -e "$tmp/rejected/addskill"

(cd "$tmp/dist/npm" && bun pm pack --ignore-scripts --destination "$tmp" --quiet)
cd "$tmp/project"
printf '{"private":true}\n' > package.json
bun install --ignore-scripts --offline "$tmp"/addskill-*.tgz
test "$(bun x --no-install addskill --version)" = 'stub:--version'
test "$(bun x --no-install addskill --help)" = 'stub:--help'
printf 'CLI distribution smoke tests passed.\n'
