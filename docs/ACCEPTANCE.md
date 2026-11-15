# HTTP actor/Phoenix parity acceptance gates

Both implementations must expose identical application-level semantics before any performance comparison:

| Request | Expected status | Body | Content type |
|---|---:|---|---|
| GET /healthz | 200 | ok | text/plain; charset=utf-8 |
| GET /hello | 200 | hello from attolang | text/plain; charset=utf-8 |
| POST /echo with text/plain | 200 | exact request bytes for valid UTF-8 input | text/plain; charset=utf-8 |
| POST /echo with text/plain; charset=utf-8 | 200 | same exact input | text/plain; charset=utf-8 |
| Other methods on those paths | 405 | method not allowed | text/plain; charset=utf-8 |
| Unknown path | 404 | not found | text/plain; charset=utf-8 |
| POST /echo with unsupported media type | 415 | text/plain required | text/plain; charset=utf-8 |
| POST /echo exceeding 16 KiB | 413 | payload too large | text/plain; charset=utf-8 |

Version-1 media-type acceptance intentionally allows exactly `text/plain` and `text/plain; charset=utf-8`. Transfer encoding/framing, MIME parsing and UTF-8 handling must be tested with raw HTTP clients; ordinary successful endpoint checks alone are not sufficient.

**Atto profile:** loopback-only 127.0.0.1:8082, 64 admitted exchanges, pool of 16 isolated request actors, 16 KiB body cap, 5-second request deadline; single-use exchange handle, actor-owned memory, sealed state, bounded admission. A compiler/runtime must prove actual enforcement. Atto guest sources use `.atto`, snake_case, no Python test tooling. Full AOT/native execution is a separate phase, not implied by syntax.

**Phoenix reference profile:** loopback-only 127.0.0.1:8083; the reference source implements route-response equivalence, but exact concurrent admission, deadline enforcement and memory quotas are **not** established merely because configuration values resemble Atto. Do not call these two systems resource-parity equivalent without enforcement proof.

## Evidence categories

1. STRUCTURAL — tracked file/source policy, negative mutation tests, checked dependency pins and CI scripts.
2. COMPILED — exact compiler SHA, compiler tree, version, toolchain, command, exit status, stdout/stderr.
3. EXECUTED — exact app SHA/tree, endpoint oracle results, actor/lifecycle checks, real runner ID, nonzero completed steps and trace logs.
4. BENCHMARKED — both exact binaries, warmed/ramped workloads, raw JSON, hardware/kernel, resource readings and confidence intervals.

Gate to benchmark: all endpoint oracles pass on BOTH implementations, 404/405/415/413 and hostile framing cases pass, no stale listener, actor allocation/reclamation and backpressure verified. Record native Atto Java/GraalVM first; LLVM, .NET, Wasm and Forge require their own runs.

## Source-free model and real-network concurrency gates

- Standalone Rust actor admission reference model: 12 deterministic/mutex-protected tests. These verify intended state-machine invariants ONLY, not a native Atto runtime, actor-owned arena or stack, or serialized/parallel native receiver semantics.
- Source-free real network test: 3 waves of 32 simultaneous HTTP requests (96 successful), eight partial-message client disconnects, and 12 successful health recovery probes. Future approved Atto code must pass the same HTTP tool on port 8082; current evidence covers only actual Phoenix on 8083.
- Neither suite demonstrates actor backpressure at the 65th request, real deadline enforcement, supervisor panic CONTROL delivery or resource parity. Native execution and backend-specific tooling remain independent release gates.
- Verified source-exact CI evidence and remaining work recorded in docs/RESULTS.md (run #43646502954).
