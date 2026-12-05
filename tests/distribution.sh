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
  https://github.com/nandahadymulya/addskills/releases/download/v*/addskill-*) ;;
  *) exit 2 ;;
esac
cp "$FIXTURE_BINARY" "$2"
CURL
chmod +x "$tmp/tools/curl"
export PATH="$tmp/tools:$PATH" FIXTURE_BINARY="$tmp/binary"
ruby -c "$tmp/dist/Formula/addskill.rb"
# ruby -c does not resolve methods, so run install with only the platform checks Homebrew has.
cat > "$tmp/formula-test.rb" <<'RUBY'
module OS
  class << self
    attr_accessor :current
    def mac?
      current == :mac
    end
    def linux?
      current == :linux
    end
  end
end
module Hardware
  class CPU
    class << self
      attr_accessor :current
      def arm?
        current == :arm
      end
      def intel?
        current == :intel
      end
    end
  end
end
class Bin
  attr_reader :installed
  def initialize
    @installed = []
  end
  def install(files)
    @installed.concat(files.keys)
  end
  def /(_name)
    self
  end
  def chmod(_mode)
  end
end
class Formula
  # The class body declares metadata that this test does not run.
  def self.method_missing(*)
  end
  def self.test
  end
  def bin
    @bin ||= Bin.new
  end
end
load ARGV.fetch(0)
{
  [:mac, :arm] => "addskill-darwin-universal",
  [:mac, :intel] => "addskill-darwin-universal",
  [:linux, :arm] => "addskill-linux-arm64",
  [:linux, :intel] => "addskill-linux-x64",
}.each do |(os, cpu), asset|
  OS.current = os
  Hardware::CPU.current = cpu
  formula = Addskill.new
  formula.install
  abort "#{os}/#{cpu} installs #{formula.bin.installed}" unless formula.bin.installed == [asset]
end
RUBY
ruby "$tmp/formula-test.rb" "$tmp/dist/Formula/addskill.rb"
dest="$tmp/install path"
sh "$tmp/dist/release/install.sh" "$dest"
test "$("$dest/addskill" --version)" = 'stub:--version'
if sh "$tmp/dist/release/install.sh" "$dest"; then
  echo "Installer overwrote an existing binary" >&2
  exit 1
fi
test "$("$dest/addskill" --version)" = 'stub:--version'
home="$tmp/test-home"
mkdir -p "$home/zsh-config"
install="$tmp/dist/release/install.sh"
plain="$home/plain bin"
HOME="$home" ZDOTDIR="$home/zsh-config" SHELL=/bin/zsh sh "$install" "$plain" > "$tmp/plain.out"
test ! -e "$home/zsh-config/.zshrc"
grep -Fq 'Not on PATH.' "$tmp/plain.out"

quoted="$home/bin with 'quote"
HOME="$home" ZDOTDIR="$home/zsh-config" SHELL=/bin/zsh sh "$install" --add-to-path "$quoted"
profile="$home/zsh-config/.zshrc"
test -f "$profile"
test "$( ( . "$profile"; command -v addskill ) )" = "$quoted/addskill"
rm "$quoted/addskill"
HOME="$home" ZDOTDIR="$home/zsh-config" SHELL=/bin/zsh sh "$install" --add-to-path "$quoted"
test "$(grep -c '# AddSkill' "$profile")" -eq 1

printf '# existing login profile\n' > "$home/.profile"
bash_bin="$home/bash bin"
HOME="$home" SHELL=/bin/bash sh "$install" --add-to-path "$bash_bin"
test ! -e "$home/.bash_profile"
test "$( ( . "$home/.profile"; . "$home/.bashrc"; command -v addskill ) )" = "$bash_bin/addskill"
test "$( ( . "$home/.profile"; . "$home/.bashrc"; printf '%s' "${PATH%%:*}" ) )" = "$bash_bin"
mv "$profile" "$home/saved-profile"
ln -s "$home/saved-profile" "$profile"
if HOME="$home" ZDOTDIR="$home/zsh-config" SHELL=/bin/zsh sh "$install" --add-to-path "$home/blocked"; then
  echo "Installer accepted editing a symlinked profile" >&2
  exit 1
fi
test ! -e "$home/blocked/addskill"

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
