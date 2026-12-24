# Original native Atto HTTP routing smoke

The file `src/http_route_smoke.atto` was written independently in this
repository without private legacy Phoenix project files. This is **not a
Phoenix server**, throughput benchmark or full actor-based HTTP system.

## Defined behavior

A loopback-only, one-shot TCP listener on port 18787 reads at most 16
fragments of 128 bytes (maximum 2048 buffered bytes), stops after a CRLF
request line, sends it to a new `HttpRouteActor`, and writes its response.

- `GET /health HTTP/1.1` returns text `ok` (200)
- `GET /json HTTP/1.1` returns JSON `{"status":"ok"}` (200)
- Other GET paths return 404; non-GET or incomplete requests return 400.
- Responses include exact `Content-Length` and `Connection: close`.
- No concurrent client sessions, keep-alive, streaming request bodies, request
  header validation, routing framework, TLS or supervision is claimed.

The GitHub Actions workflow runs a Python standard-library **source-contract**
test to check response bytes, actor ownership shape, bounded ingress and
routing decisions. It is not compilation or execution of the Atto guest.

Native Java/GraalVM compiler execution, HTTP TCP probe, cancellation behavior,
100s of concurrent connections, full AOT, LLVM/.NET parity, and genuine Elixir
Phoenix comparison remain **NOT_EXECUTED**. Do not copy legacy private source
pending independent security/source-organization approval.
