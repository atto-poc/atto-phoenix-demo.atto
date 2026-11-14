# Executed comparison evidence

**No comparative throughput/latency measurements yet (2026-11-14).** Both implementations must pass equivalent real-network contracts *before* a paired load test. The Atto guest remains blocked from import by [source security incident #22](https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/22).

## Actual executed evidence

- Phoenix 1.8.16 + Bandit 1.14.1 under Elixir 1.19.7 / OTP 28: [GitHub Actions run #43643678138](https://github.com/atto-poc/atto-phoenix-demo.atto/actions/runs/43643678138), commit `134e860d9312265c5c4349a1f9456dbc89c0e793`: **8 ExUnit router cases + 8 live HTTP smoke cases + 20 Rust raw-wire cases PASS** (36 checks, 0 failures). Native Atto execution was **not** invoked.
- Full 16,384-byte body accepted; 16,385-byte body produced 413; invalid UTF-8 produced 400; conflicting Content-Length and TE+CL both produced 400. The Rust oracle preserves bytes received before a TCP reset, so a reset **without** an actual error response does not masquerade as 413.
- Paired benchmark tool `bench/compare.sh` is a **prepared protocol** only; no production, memory, CPU or throughput claims follow from source or structural CI. Latest-head CI must be rechecked after further edits.

| Implementation | Source and toolchain evidence | Compiled | Actual HTTP tests | Paired load test | RPS | p50 | p95 | p99 | Peak RSS |
|---|---|---|---|---|---|---|---|---|---|
| Atto Java/GraalVM | source migration denied pending independent approval | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |
| Elixir Phoenix 1.8.16 + Bandit 1.14.1 | Mix lock committed; run #43643678138 | PASS (BEAM) | PASS (8+20 live cases) | NOT EXECUTED | — | — | — | — | — |
| Atto LLVM full AOT | no approved source/build evidence | NOT EXECUTED | NOT EXECUTED | NOT EXECUTED | — | — | — | — | — |

Never fill performance cells with estimates, server mocks, or tests of only one implementation. Any future ranking must link immutable sources and binaries, raw JSON, server CPU/RSS metrics, sampling protocol, host resource isolation and independent review. Report cold start separately from steady state.
