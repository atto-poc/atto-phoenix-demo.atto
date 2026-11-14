# Executed comparison results

**NO MEASURED RESULTS (2026-11-14).** The table stays empty until both actual server processes and their tested response oracles are proven.

| Implementation | Exact source/toolchain | Native compile | Real HTTP semantics | Sustained load | RPS | p50 | p95 | p99 | Peak RSS |
|---|---|---|---|---|---|---|---|---|---|
| Atto Java/GraalVM | pending independent pinned import | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |
| Elixir Phoenix 1.8.16 | candidate reference; lockfile pending | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |
| Atto LLVM full AOT | future backend | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |

Do not fill with estimated or host-mock numbers. Every filled result must link to immutable PR/commit, runner evidence, raw benchmark outputs and an environment manifest. Compare both single-core and unconstrained CPU, and report compiler startup/cold start separately from steady-state throughput.
