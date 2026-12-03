#!/bin/sh
set -eu

if [ "$#" -ne 2 ] || [ "$1" != claude ] || [ -z "$2" ]; then
  printf 'Usage: %s claude <repository-root>\n' "$0" >&2
  exit 2
fi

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

if is_expected_link; then
  printf 'CLAUDE.md already points to AGENTS.md.\n'
  exit 0
fi

if [ -e CLAUDE.md ] || [ -L CLAUDE.md ]; then
  printf 'Preserving the existing CLAUDE.md; no changes made.\n' >&2
  exit 1
fi

ln -s AGENTS.md CLAUDE.md
if ! is_expected_link; then
  printf 'Could not verify CLAUDE.md as a relative link to AGENTS.md.\n' >&2
  exit 1
fi
printf 'Created CLAUDE.md -> AGENTS.md.\n'
