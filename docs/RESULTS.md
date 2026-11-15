# Executed comparison evidence — 2026-11-14

**NO COMPARATIVE THROUGHPUT OR LATENCY MEASUREMENTS.** No Atto native runtime was executed. Source transfer remains blocked under security incidents #22 and #77.

## Latest executed receipt

- [Successful destination-local CI run #43646502954](https://github.com/atto-poc/atto-phoenix-demo.atto/actions/runs/43646502954), commit d763c0742db15e9653d1d7b72f37ec005f950f95. No private legacy source or compiler copied.
- Real Phoenix/Bandit: 8/8 Elixir router tests, 8/8 HTTP smoke cases, 20/20 wire-contract cases, 96/96 concurrent-wave HTTP requests (3 rounds of 32), 8 interrupted clients with 12 passing recovery/liveness checks.
- Model only: 12/12 standalone Rust actor admission and supervisor lifecycle model tests. This is NOT native Atto execution, actor heap isolation, deadline enforcement, or AOT.
- Parser and fail-closed gates: 7/7 HTTP wire parser selftests, 5/5 concurrency parser selftests, 15/15 negative oha JSON scenarios with one accepted valid fixture, 7/7 benchmark preflight negative scenarios.
- Real Phoenix checks include exact 16 KiB acceptance, 16 KiB + 1 rejection, invalid UTF-8 rejection and explicit 400 for ambiguous TE/CL and conflicting Content-Length.

| Target | Compiled and actually executed | Real HTTP semantics | Admission and supervisor behavior | Paired throughput / p50 / p95 / p99 / RSS |
|---|---|---|---|---|
| Atto Java/GraalVM | NOT EXECUTED | NOT EXECUTED | Rust MODEL ONLY | NOT MEASURED |
| Phoenix 1.8.16 + Bandit 1.14.1 | YES, BEAM executable | 8 HTTP smokes + 20 wire + 96 concurrent | Does not claim Atto actor/resource parity | NOT MEASURED |
| Atto LLVM full AOT | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | NOT MEASURED |

The 96 requests verify limited concurrent HTTP correctness, not server throughput or enforced 64-admission limit. The model's mutex and supervisor queue do not constitute proof of an Atto runtime. Require exact Atto compiler/app commit and tree receipts, real guest execution, ownership and panic tests, and paired resources before recording any performance claims.

Source security incident references: https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/22 and https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/77.
