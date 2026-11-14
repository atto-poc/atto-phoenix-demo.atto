# AttoLang Phoenix-style server vs Elixir Phoenix

**Canonical AttoLang project (migration in progress).** This repository is the home for a bounded actor-native HTTP demo and a controlled, apples-to-apples performance study against the actual Elixir Phoenix framework.

## Status

- **Atto native executable:** not imported, not compiled, not run.
- **Legacy sources:** `ores-truffle-oreslang/oreslang-phoenix-server.ores`, including unmerged `.atto` HTTP/security branches.
- **Cross-org source transfer:** on hold until independent review clears [conformance security issue #22](https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/22).
- **Phoenix reference:** Phoenix 1.8.16 + Bandit compiled; 8/8 in-process router and 8/8 actual loopback HTTP cases passed in [CI run #43642935329](https://github.com/atto-poc/atto-phoenix-demo.atto/actions/runs/43642935329). No load test.
- **Performance:** no collected numbers; never treat a source-only check as server execution.

Read [migration status](docs/MIGRATION.md), [contract and parity gates](docs/ACCEPTANCE.md), [benchmark protocol](bench/README.md), and [results ledger](docs/RESULTS.md).

First goal: exact responses for `GET /healthz`, `GET /hello` and `POST /echo`, including 404/405/415/413 cases. After real compiler/guest evidence, compare median/p95/p99 latency, RPS, memory, CPU and sustained load, and then pursue channels, PubSub and LiveView-level semantics.

AttoLang and Phoenix/BEAM are different implementations. This project must **not** advertise drop-in Phoenix or Plug compatibility, full AOT across backends, or zero-GC guarantees without separate executed evidence.
