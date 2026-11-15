#!/usr/bin/env bash
# Only measures two independently running, contract-conformant servers.
set -euo pipefail
export LC_ALL=C
bad() { echo "BENCHMARK_PREFLIGHT_REJECTED: $*" >&2; exit 64; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
a="${ATTO_SOURCE_SHA:-}"; p="${PHOENIX_SOURCE_SHA:-}"
[[ "$a" =~ ^[a-f0-9]{40}$ ]] || bad "ATTO_SOURCE_SHA missing/invalid"
[[ "$p" =~ ^[a-f0-9]{40}$ ]] || bad "PHOENIX_SOURCE_SHA missing/invalid"
[[ "$p" == "$(git -C "$root" rev-parse HEAD)" ]] || bad "Phoenix source ref differs from benchmark checkout"
duration="${SECONDS_PER_SAMPLE:-60}"; reps="${REPETITIONS:-5}"
[[ "$duration" =~ ^[0-9]+$ ]] && (( duration >= 60 )) || bad "sample under 60 seconds"
[[ "$reps" =~ ^[0-9]+$ ]] && (( reps >= 5 && reps <= 20 )) || bad "invalid repetition count"
for binary in oha rustc git sha256sum shuf uname nproc jq; do
  command -v "$binary" >/dev/null || bad "missing $binary"
done
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
rustc --edition=2021 -D warnings -O "$root/bench/http_wire_contracts.rs" -o "$tmp/wire"
"$tmp/wire" 8082
"$tmp/wire" 8083
out_root="${OUT_DIR:-$root/bench/results}"
mkdir -p -- "$out_root"
out="$(mktemp -d "$out_root"/paired-XXXXXX)"
{
  echo "classification=UNREVIEWED_PAIRED_MEASUREMENT"
  echo "atto_source_sha=$a"
  echo "phoenix_source_sha=$p"
  echo "bench_tree=$(git -C "$root" rev-parse 'HEAD^{tree}')"
  echo "mix_lock_sha256=$(sha256sum "$root/baseline/phoenix/mix.lock" | cut -d' ' -f1)"
  echo "oracle_sha256=$(sha256sum "$tmp/wire" | cut -d' ' -f1)"
  echo "uname=$(uname -a)"
  echo "cpus=$(nproc)"
  echo "oha=$(oha --version)"
  echo "oha_sha256=$(sha256sum "$(command -v oha)" | cut -d' ' -f1)"
  echo "rustc=$(rustc --version)"
  echo "duration=$duration"
  echo "repetitions=$reps"
  echo "utc=$(date -u +%FT%TZ)"
} > "$out/manifest.txt"
args=(--no-tui --output-format json --disable-keepalive -H 'Connection: close')
for label in atto phoenix; do
  if [[ "$label" == atto ]]; then port=8082; else port=8083; fi
  oha "${args[@]}" -z 30s -c 32 "http://127.0.0.1:$port/hello" > "$out/warmup-$label.json"
  bash "$root/bench/validate_oha.sh" "$out/warmup-$label.json"
done
for ((round=1; round<=reps; round++)); do
  for concurrency in 1 32 128; do
    mapfile -t order < <(shuf -e atto phoenix)
    echo "$round $concurrency ${order[*]}" >> "$out/order.txt"
    for label in "${order[@]}"; do
      if [[ "$label" == atto ]]; then port=8082; else port=8083; fi
      dest="$out/$label-c$concurrency-r$round.json"
      oha "${args[@]}" -z "${duration}s" -c "$concurrency" "http://127.0.0.1:$port/hello" > "$dest"
      bash "$root/bench/validate_oha.sh" "$dest"
      "$tmp/wire" "$port" > "$out/$label-c$concurrency-r$round-contracts.log"
    done
  done
done
echo "PAIRED_RAW_RESULTS_CAPTURED output=$out; no independently reviewed ranking"
