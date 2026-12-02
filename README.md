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

<!-- atto-poc-roadmap-v1 -->
## Implementation roadmap

Proposed work, not verified functionality. Preserve existing evidence and holds.

**First executable demo:** After migration hold clears, execute documented health, hello, echo and negative HTTP cases against Phoenix baseline.

### Architecture
- HTTP router
- request actors
- PubSub
- channels
- benchmark harness

Use typed operations, explicit state ownership, bounded queues and replaceable I/O adapters.

### Milestones
1. Define state, operations, errors, package entry point and deterministic reference fixture.
2. Implement the components above and compare the demo against the reference.
3. Add applicable concurrency, cancellation, backpressure, resource bounds and negative tests.
4. Add applicable persistence and networking; exercise interruption, duplication and recovery.
5. Check domain invariants through property tests and bounded model checking or SMT where appropriate; record assumptions and counterexamples.
6. Qualify real guest execution and benchmark throughput, p50/p95/p99 latency, peak memory and allocations on pinned workloads.

### Acceptance
- No migration or performance claim before real guest evidence and existing review gates.
- Distinguish planned, implemented, executed, host-only, unsupported and NOT_EXECUTED; zero-step CI is not evidence.
- Test applicable Java, Rust, LLVM, Forge, Cranelift, .NET, WASM and JS independently. AOT/zero guest GC are targets where supported; pin source/compiler SHAs and runner receipts.
- Keep reproducible fixtures and report compiler/runtime/library gaps upstream.

Layout: `src/` domain/adapters, `tests/` fixtures, `formal/` models, `bench/` workloads, `docs/` evidence. See [spec](https://github.com/atto-lang/atto-spec) and [POC conformance](https://github.com/atto-poc/atto-poc-conformance).
<!-- /atto-poc-roadmap-v1 -->

<!-- atto-poc-implementation-v2 -->
## Detailed implementation design (proposed)

**Components:** HTTP connection actors, router, bounded request/response adapter, PubSub and channel actors. Use explicit state owners and bounded typed messages.

### Algorithm and implementation order
Honor existing migration hold and benchmark contracts; stage only design until cleared. After clearance qualify real guest health/hello/echo parity, then bounded PubSub fanout and channel state. Use existing Phoenix reference workload unchanged.

### Executable acceptance workload
Exact status/body/header tests for documented routes including 404/405/415/413; load test only after actual guest execution and parity. Add channel reconnect fixtures later.

### Formal obligations
Request isolation, bounded body/mailbox, no cross-session state access; compare exact responses before benchmarking. Document assumptions, model bounds and counterexamples; model evidence does not certify guest execution.

### Benchmark
Compare pinned Phoenix and Atto configurations under identical load; report p50/p95/p99, RPS, CPU, RSS and allocation behavior. Pin workload, compiler/source SHAs, environment and actual runner; record raw measurements.

### Delivery gates
- Deterministic Atto fixture with independent oracle and negative tests.
- Real guest integration and bounded-resource/failure tests, when authorized.
- Formal checks and applicable backend parity; AOT/zero-guest-GC require measured evidence. Host-only and zero-step CI are not guest evidence.
<!-- /atto-poc-implementation-v2 -->
