#!/usr/bin/env bash
# Executed-loopback protocol checks: Phoenix only, never an Atto guest.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then
    kill -TERM "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
  rm -rf -- "$tmp"
}
trap cleanup EXIT

# Never count a preexisting listener's response as our own benchmark program.
if (exec 3<>/dev/tcp/127.0.0.1/8083) 2>/dev/null; then
  echo "PORT_COLLISION: Phoenix loopback:8083" >&2
  exit 73
fi
(
  cd "$root/baseline/phoenix"
  exec env MIX_ENV=prod mix run --no-halt
) >"$tmp/server.log" 2>&1 &
pid=$!

ready=0
for _ in {1..120}; do
  if ! kill -0 "$pid" 2>/dev/null; then
    cat "$tmp/server.log" >&2
    echo 'Phoenix process exited before readiness' >&2
    exit 1
  fi
  if curl --silent --max-time 2 --fail http://127.0.0.1:8083/healthz -o "$tmp/health" &&
     [[ "$(cat "$tmp/health")" == ok ]]; then
    ready=1
    break
  fi
  sleep 0.5
done
[[ "$ready" == 1 ]] || { cat "$tmp/server.log" >&2; echo "Phoenix startup timed out" >&2; exit 1; }

assert_http() {
  local method="$1" path="$2" mime="$3" payload="$4" want_status="$5" want_body="$6"
  local args=(--silent --show-error --http1.1 --max-time 5 -H 'Connection: close' -X "$method")
  if [[ "$method" == POST ]]; then
    args+=(-H "Content-Type: $mime" --data-binary "$payload")
  fi
  local status
  status="$(curl "${args[@]}" -D "$tmp/headers" -o "$tmp/body" -w '%{http_code}' "http://127.0.0.1:8083$path")"
  [[ "$status" == "$want_status" ]] || { echo "bad status $method $path: $status expected=$want_status" >&2; exit 1; }
  printf '%s' "$want_body" > "$tmp/expected"
  cmp -s "$tmp/expected" "$tmp/body" || { echo "bad body $method $path" >&2; exit 1; }
  grep -qiF 'content-type: text/plain; charset=utf-8' "$tmp/headers" ||
    { echo "bad/missing HTTP content type $method $path" >&2; exit 1; }
  printf 'PASS %s %s -> %s\n' "$method" "$path" "$status"
}

assert_http GET /healthz '' '' 200 ok
assert_http GET /hello '' '' 200 'hello from attolang'
assert_http POST /echo text/plain ping 200 ping
assert_http POST /echo 'text/plain; charset=utf-8' café 200 café
assert_http POST /hello '' '' 405 'method not allowed'
assert_http GET /absent '' '' 404 'not found'
assert_http POST /echo application/json '{}' 415 'text/plain required'
assert_http POST /echo text/plainx ping 415 'text/plain required'
/tmp/atto-phoenix-wire-oracle 8083
/tmp/atto-phoenix-concurrency 8083
printf '%s\n' 'PHOENIX_REAL_LOOPBACK_HTTP_PASS basic_cases=8 plus_rust_wire_cases=20'
