#!/bin/sh
set -eu

if [ "$#" -ne 2 ] || [ -z "$2" ] || { [ "$1" != claude ] && [ "$1" != claude-import ]; }; then
  printf 'Usage: %s claude|claude-import <repository-root>\n' "$0" >&2
  exit 2
fi
mode=$1

if ! CDPATH= cd -- "$2"; then
  exit 1
fi

if [ ! -f AGENTS.md ] || [ -L AGENTS.md ]; then
  printf 'Expected a regular AGENTS.md in the repository root.\n' >&2
  exit 1
fi

is_expected_link() {
  [ -L CLAUDE.md ] && [ "$(readlink CLAUDE.md)" = AGENTS.md ]
}

is_expected_import() {
  [ -f CLAUDE.md ] && [ ! -L CLAUDE.md ] || return 1
  first=
  IFS= read -r first <CLAUDE.md || :
  [ "$first" = @AGENTS.md ]
}

# A valid import works with or without symlinks, so either mode keeps it.
if is_expected_import; then
  printf 'CLAUDE.md already imports AGENTS.md.\n'
  exit 0
fi

if [ "$mode" = claude ] && is_expected_link; then
  printf 'CLAUDE.md already points to AGENTS.md.\n'
  exit 0
fi

if [ -e CLAUDE.md ] || [ -L CLAUDE.md ]; then
  printf 'Preserving the existing CLAUDE.md; no changes made.\n' >&2
  exit 1
fi

if [ "$mode" = claude-import ]; then
  printf '@AGENTS.md\n' >CLAUDE.md
  if ! is_expected_import; then
    printf 'Could not verify CLAUDE.md as an import of AGENTS.md.\n' >&2
    exit 1
  fi
  printf 'Created CLAUDE.md importing AGENTS.md.\n'
  exit 0
fi

ln -s AGENTS.md CLAUDE.md
if ! is_expected_link; then
  printf 'Could not verify CLAUDE.md as a relative link to AGENTS.md.\n' >&2
  exit 1
fi
printf 'Created CLAUDE.md -> AGENTS.md.\n'
