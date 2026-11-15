#!/usr/bin/env bash
# Single-server "benchmark" bypassed parity gates. Fail closed.
set -euo pipefail
echo 'BENCHMARK_SINGLE_SERVER_DISABLED: use bench/compare.sh after both Atto and Phoenix are independently attested' >&2
exit 64
