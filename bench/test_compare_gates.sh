#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
reject() {
  if "$@" >"$tmp/out" 2>"$tmp/err"; then echo "UNEXPECTED_BENCHMARK_SUCCESS" >&2; exit 1; fi
  grep -q BENCHMARK_PREFLIGHT_REJECTED "$tmp/err" || { cat "$tmp/err" >&2; exit 1; }
}
zero="$(printf '%040d' 0)"
reject env -u ATTO_SOURCE_SHA -u PHOENIX_SOURCE_SHA bash "$root/bench/compare.sh"
reject env ATTO_SOURCE_SHA=invalid bash "$root/bench/compare.sh"
reject env ATTO_SOURCE_SHA="$zero" PHOENIX_SOURCE_SHA=bad bash "$root/bench/compare.sh"
reject env ATTO_SOURCE_SHA="$zero" PHOENIX_SOURCE_SHA="$zero" bash "$root/bench/compare.sh"
current="$(git -C "$root" rev-parse HEAD)"
reject env ATTO_SOURCE_SHA="$zero" PHOENIX_SOURCE_SHA="$current" SECONDS_PER_SAMPLE=1 bash "$root/bench/compare.sh"
reject env ATTO_SOURCE_SHA="$zero" PHOENIX_SOURCE_SHA="$current" REPETITIONS=1 bash "$root/bench/compare.sh"
if bash "$root/bench/run.sh" >"$tmp/out" 2>"$tmp/err"; then
  echo 'TEST_FAILURE: legacy single-server benchmark enabled' >&2; exit 1
fi
grep -q 'BENCHMARK_SINGLE_SERVER_DISABLED' "$tmp/err" || exit 1
echo 'PAIRED_BENCHMARK_NEGATIVE_GATES_PASS cases=7'
