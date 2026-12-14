#!/usr/bin/env bash
# One complete oha JSON object; empty JSON/transport failures are NOT success.
set -euo pipefail
fail() { printf 'OHA_SAMPLE_REJECTED: %s\n' "$*" >&2; exit 65; }
[[ "$#" -eq 1 ]] || fail 'expected exactly one result file'
[[ -f "$1" && ! -L "$1" && -s "$1" ]] || fail 'missing, empty, or symlinked result'
command -v jq >/dev/null 2>&1 || fail 'jq required'
if ! jq -es '
  length == 1 and
  (.[0] as $r |
    ($r | type == "object") and
    ($r.summary.successRate | type == "number" and isfinite) and
    ($r.summary.successRate == 1) and
    ($r.summary.total | type == "number" and isfinite) and
    ($r.summary.total > 0) and
    ($r.summary.requestsPerSec | type == "number" and isfinite) and
    ($r.summary.requestsPerSec > 0) and
    ($r.statusCodeDistribution | type == "object") and
    (($r.statusCodeDistribution | keys) == ["200"]) and
    ($r.statusCodeDistribution["200"] | type == "number" and isfinite and . == floor and . <= 9007199254740991) and
    ($r.statusCodeDistribution["200"] > 0) and
    ($r.errorDistribution | type == "object") and
    ($r.errorDistribution | length == 0) and
    ($r.latencyPercentiles.p50 | type == "number" and isfinite) and
    ($r.latencyPercentiles.p95 | type == "number" and isfinite) and
    ($r.latencyPercentiles.p99 | type == "number" and isfinite) and
    ($r.latencyPercentiles.p50 >= 0) and
    ($r.latencyPercentiles.p50 <= $r.latencyPercentiles.p95) and
    ($r.latencyPercentiles.p95 <= $r.latencyPercentiles.p99)
  )
' "$1" >/dev/null 2>&1; then
  fail 'invalid metrics, non-200, transport errors, zero throughput, bad percentiles or multiple JSON documents'
fi
printf 'OHA_SAMPLE_VERIFIED source=%s success=100pct status=200 errors=0\n' "$1"
