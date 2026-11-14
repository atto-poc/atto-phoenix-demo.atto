# Reproducible Phoenix / Atto throughput study

Use [oha](https://github.com/hatoo/oha), a Rust HTTP load generator, for **the same HTTP workload** against each independently started server. The former one-sided `run.sh` is now disabled: it bypassed cross-server equivalence checks. Use only `bench/compare.sh` to collect paired samples.

1. Prepare Elixir Phoenix baseline under `baseline/phoenix`. Use the committed `mix.lock` and check that the resolved dependencies do not drift. Start with `mix run --no-halt`; verify `127.0.0.1:8083` is listening.
2. After security approval and reviewed Atto source import, build/launch with the exact independently pinned compiler and confirm `127.0.0.1:8082` on its OWN process.
3. Install and pin the same oha binary version and hash, warm each service for 30 seconds, and execute each workload at concurrency 1, 32 and 128 for at least 60 seconds. Run five randomized-order repetitions, alternating which server runs first on the SAME isolated hardware.
4. After independent verification of both servers and exact source identities, run `bench/compare.sh`; results go under `bench/results/paired-*`.
5. For comparable resource claims, record CPU affinity, kernel, clocks/governor, memory, release mode, compiler flags, BEAM schedulers, Atto worker count, actor pool, OS socket settings, server logs, machine architecture, raw HTTP result validation and loadgen version.

The initial benchmark uses fresh HTTP/1.1 connections (explicit `Connection: close`) to simplify exactness and isolate each response. This measures transport/accept costs as well as application execution. Add **separate** controlled keep-alive, pipelining and TLS workloads later, never mix those measurements. Use error-rate, timeout, backpressure and percentile distributions; no throughput ranking from synthetic or missing runs.

These workloads test a tiny HTTP actor application, **not Phoenix feature parity**. Future equivalent workloads: router with path params, JSON (safe decode), concurrent channel subscriptions/PubSub, supervised actor crash/restart, WebSocket fanout, LiveView patch bandwidth, long-lived connections, cancellation and graceful drain.

## Native wire acceptance harness

`bench/http_wire_contracts.rs` is an independently authored, dependency-free Rust HTTP/1.1 wire oracle. Compile using `rustc --edition=2021 -D warnings -O bench/http_wire_contracts.rs -o http_wire_contracts` and invoke with loopback port `8083` for Phoenix, or `8082` for a separately approved, executed Atto guest. The suite tests 20 behaviors, including exact 16 KiB/16 KiB+1 boundaries, invalid UTF-8, TE/CL ambiguity and conflicting Content-Length. Malformed requests must receive a 4xx or terminal close; they cannot be marked successful simply because a TCP connection existed. This is **semantic conformance**, not throughput benchmarking.

## Paired benchmark driver

After authorization and **both** executed servers are available, `bench/compare.sh` checks 20 Rust wire contracts against each port **before any load testing**. It requires exact 40-hex `ATTO_SOURCE_SHA` and `PHOENIX_SOURCE_SHA` values, warmups, at least five randomized paired repetitions per concurrency (1, 32, 128), and saves raw oha JSON, toolchain/host provenance and post-sample wire checks. The source SHAs are operator-supplied metadata, **not verified identities of running binaries**; audit executable provenance and error-rate outputs separately. No private source is copied or executed by this script.

```bash
ATTO_SOURCE_SHA=<reviewed-Atto-commit> PHOENIX_SOURCE_SHA="$(git rev-parse HEAD)" bash bench/compare.sh
```

GitHub Actions exercises seven negative preflight cases without starting either server.

## Current blocking items

Old private Atto guest is not transferred under open security incidents #22 and #77. Verified destination-local CI run #43646502954 passed real Phoenix HTTP and 96 concurrent requests and 12 source-free model-only actor tests. No Atto native runtime execution, resource parity or paired performance measurement exists.

The `bench/validate_oha.sh` gate requires exactly one well-formed JSON report, 100% HTTP 200s, no transport errors, positive throughput and consistent p50/p95/p99 values. Every warmup and measured sample is checked; an `oha` zero exit code or nonempty file is insufficient. These checks do **not** establish actual binary identity or independent benchmark review.

## Concurrent HTTP and modeled actor contracts

Real-network source-free regression: compile bench/http_concurrency.rs with rustc --edition=2021 -D warnings -O, then run on port 8083 against real Phoenix; use 8082 only after independently approved real Atto runtime execution. Runs 96 concurrent-wave requests, eight aborted sockets, twelve health probes and five parser selftests. These are stability checks, not throughput.

Reference state-machine: compile bench/actor_admission_model.rs using rustc --test and run its 12 tests. Models 16 actor identities, a 64-request admission ceiling, generation-safe tickets, timeouts, supervisor CONTROL priority and restart epochs. The results prove the Rust model only, never actual Atto actor scheduling or heap/stack behavior.

See docs/ACTOR_CONTRACT.md, docs/CONCURRENCY.md and docs/RESULTS.md for explicit evidence limitations.
