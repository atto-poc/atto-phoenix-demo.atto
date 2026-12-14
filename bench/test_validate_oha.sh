#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"; trap 'rm -rf -- "$tmp"' EXIT
valid="$tmp/valid.json"
cat > "$valid" <<'JSON'
{
  "summary":{"successRate":1,"total":60,"requestsPerSec":100.5},
  "statusCodeDistribution":{"200":6000},
  "errorDistribution":{},
  "latencyPercentiles":{"p50":0.001,"p95":0.002,"p99":0.003}
}
JSON
bash "$root/bench/validate_oha.sh" "$valid" > /dev/null
reject() {
  if bash "$root/bench/validate_oha.sh" "$1" >"$tmp/out" 2>"$tmp/err"; then
    echo "TEST_FAILURE: accepted invalid oha sample $1" >&2; exit 1
  fi
  grep -q '^OHA_SAMPLE_REJECTED:' "$tmp/err" || { cat "$tmp/err" >&2; exit 1; }
}
mutate() {
  jq "$1" "$valid" > "$tmp/$2.json"
  reject "$tmp/$2.json"
}
mutate '.summary.successRate = 0.95' bad_success
mutate '.statusCodeDistribution = {"200":3,"500":1}' mixed_status
mutate '.statusCodeDistribution = {"500":1}' bad_status
mutate '.errorDistribution = {"connection-reset":2}' transport_error
mutate '.summary.requestsPerSec = 0' zero_rps
mutate '.summary.total = 0' zero_total
mutate '.statusCodeDistribution["200"] = 0.5' fractional_count
mutate '.statusCodeDistribution["200"] = 9007199254740992' unsafe_count
for field in total requestsPerSec; do
  sed "s/\"$field\":[0-9.]*/\"$field\":1e999/" "$valid" > "$tmp/infinite-$field.json"
  reject "$tmp/infinite-$field.json"
done
sed 's/"p99":0.003/"p99":1e999/' "$valid" > "$tmp/infinite-p99.json"
reject "$tmp/infinite-p99.json"
mutate '.latencyPercentiles.p95 = 0.0001' unordered_p95
mutate '.latencyPercentiles.p99 = -1' negative_p99
mutate 'del(.statusCodeDistribution)' missing_status
mutate '.statusCodeDistribution = {}' empty_status
mutate '.latencyPercentiles.p50 = "fast"' string_percentile
printf '%s\n%s\n' "$(cat "$valid")" "$(cat "$valid")" > "$tmp/two.json"
reject "$tmp/two.json"
printf '{"summary":' > "$tmp/malformed.json"; reject "$tmp/malformed.json"
: > "$tmp/empty.json"; reject "$tmp/empty.json"
ln -s "$valid" "$tmp/symlink.json"; reject "$tmp/symlink.json"
echo 'OHA_SAMPLE_NEGATIVE_GATES_PASS scenarios=20 valid=1'
