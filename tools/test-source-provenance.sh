#!/usr/bin/env bash
set -euo pipefail
guard="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-source-provenance.sh"
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
git -C "$temp" init -q
printf 'new code only\n' >"$temp/README.md"
git -C "$temp" add README.md
bash "$guard" "$temp" >/dev/null
mkdir -p "$temp/src"
printf 'restricted legacy sample\n' >"$temp/src/legacy.ores"
git -C "$temp" add src/legacy.ores
if bash "$guard" "$temp" >/dev/null 2>&1; then
  echo 'FAIL: legacy .ores source admitted' >&2
  exit 1
fi
git -C "$temp" rm -q -f src/legacy.ores
ln -s /etc/passwd "$temp/external-link"
git -C "$temp" add external-link
if bash "$guard" "$temp" >/dev/null 2>&1; then
  echo 'FAIL: symlink admitted' >&2
  exit 1
fi
git -C "$temp" rm -q -f external-link
mkdir -p "$temp/legacy-source"
printf 'private\n' >"$temp/legacy-source/moved.atto"
git -C "$temp" add legacy-source/moved.atto
if bash "$guard" "$temp" >/dev/null 2>&1; then
  echo 'FAIL: legacy-source path admitted' >&2
  exit 1
fi
git -C "$temp" rm -q -f legacy-source/moved.atto
printf '[submodule "vendor"]\n' >"$temp/.gitmodules"
if bash "$guard" "$temp" >/dev/null 2>&1; then
  echo 'FAIL: .gitmodules admitted' >&2
  exit 1
fi
rm "$temp/.gitmodules"
bash "$guard" "$temp" >/dev/null
echo 'SOURCE_PROVENANCE_GUARD_TESTS=PASS'
