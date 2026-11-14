#!/usr/bin/env bash
# Exact-body smoke before a Rust oha benchmark. No server launched here.
set -euo pipefail
: "${BASE_URL:?Set BASE_URL to independently running server (127.0.0.1:8082 or :8083)}"
: "${LABEL:?Set LABEL=atto or LABEL=phoenix}"
command -v oha >/dev/null || { echo "oha (Rust load generator) is required" >&2; exit 69; }
command -v curl >/dev/null || { echo "curl is required for semantic smoke checks" >&2; exit 69; }
case "$BASE_URL" in
  http://127.0.0.1:8082|http://127.0.0.1:8083) ;;
  *) echo "Refuse non-loopback or unexpected port" >&2; exit 64 ;;
esac
case "$LABEL" in atto|phoenix) ;; *) exit 64 ;; esac

base="${BASE_URL%/}"
out="${OUT_DIR:-bench/results}/$LABEL"
mkdir -p "$out"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

check() {
  local method="$1" path="$2" body="$3" mime="$4" expected="$5" payload="$6"
  local status
  status="$(curl --http1.1 -sS --max-time 5 -X "$method" -H 'Connection: close' \
    -H "Content-Type: $mime" --data-binary "$payload" \
    -o "$tmp/body" -w '%{http_code}' "$base$path")" || exit 1
  [[ "$status" == "$expected" ]] || { echo "bad status for $method $path: $status" >&2; exit 1; }
  printf '%s' "$body" > "$tmp/expected"
  cmp -s "$tmp/expected" "$tmp/body" || { echo "bad exact body for $method $path" >&2; exit 1; }
}
check GET /healthz ok text/plain 200 ""
check GET /hello 'hello from attolang' text/plain 200 ""
check POST /echo ping text/plain 200 ping
check POST /echo 'text/plain required' application/json 415 '{}'
check GET /absent 'not found' text/plain 404 ""
echo "SMOKE_PASS: $LABEL actual HTTP status/body contracts"

oha --version > "$out/oha-version.txt"
for concurrency in 1 32 128; do
  # One response per new connection for the initial comparable baseline.
  oha --no-tui --output-format json --disable-keepalive \
    --duration 60s --concurrency "$concurrency" \
    -H 'Connection: close' "$base/hello" > "$out/hello-c$concurrency.json"
done
printf '%s\n' "BENCHMARK_RUN_COMPLETED label=$LABEL base=$base (nonempty JSON does not attest remote CI)"
