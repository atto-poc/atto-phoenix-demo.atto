# Executed comparison results

**NO PERFORMANCE MEASUREMENTS (2026-11-14).** Phoenix alone compiled and ran exact HTTP tests on [CI run #43642935329](https://github.com/atto-poc/atto-phoenix-demo.atto/actions/runs/43642935329) (before mix.lock was committed); native Atto is not imported or executed. Do not compare throughput until both servers execute.

| Implementation | Exact source/toolchain | Native compile | Real HTTP semantics | Sustained load | RPS | p50 | p95 | p99 | Peak RSS |
|---|---|---|---|---|---|---|---|---|---|
| Atto Java/GraalVM | pending independent pinned import | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |
| Elixir Phoenix 1.8.16 + Bandit 1.14.1 | pinned Mix lock, CI run #43642935329 | PASS | PASS (8 router + 8 HTTP cases) | NOT EXECUTED | — | — | — | — | — |
| Atto LLVM full AOT | future backend | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |

Do not fill with estimated or host-mock numbers. Every filled result must link to immutable PR/commit, runner evidence, raw benchmark outputs and an environment manifest. Compare both single-core and unconstrained CPU, and report compiler startup/cold start separately from steady-state throughput.
