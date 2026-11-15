#!/usr/bin/env bash
# Defense-in-depth admission only; this does NOT certify the provenance of
# renamed or copied text. Independent source-owner approval is still required.
set -euo pipefail
repo="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$repo"
git rev-parse --is-inside-work-tree >/dev/null
if [[ -f .gitmodules ]]; then
  echo 'PROVENANCE_REJECT: submodules require separate source approval' >&2
  exit 1
fi
while IFS= read -r -d '' entry; do
  mode="${entry%% *}"
  path="${entry#*$'\t'}"
  case "$mode" in
    120000|160000)
      echo "PROVENANCE_REJECT: symlink or submodule: $path" >&2
      exit 1
      ;;
  esac
  case "$path" in
    *.ores|legacy-source/*|upstream-private/*)
      echo "PROVENANCE_REJECT: unapproved legacy-source path: $path" >&2
      exit 1
      ;;
  esac
done < <(git ls-files -s -z)
echo 'PROVENANCE_MECHANICAL_GUARD=PASS; SOURCE_TRANSFER_APPROVAL=NOT_ESTABLISHED'
