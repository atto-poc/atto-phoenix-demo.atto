# Shared real-network concurrency and disconnect recovery

The independent Rust tool bench/http_concurrency.rs opens 32 simultaneous connections in each of 3 waves, mixing exact-body POST /echo and GET /hello requests.
Each of the 96 HTTP exchanges validates status 200, Content-Type, response framing and unique body content; the tool checks health after every wave.
It then opens eight deliberately incomplete POST requests and abandons their sockets, checking /healthz after each disconnect.
The five parser self-checks reject malformed responses before the network suite runs.

The Phoenix CI executes the tool against the actual Elixir/Bandit listener on 127.0.0.1:8083. A native Atto guest must later pass the *identical* tool on 127.0.0.1:8082.
Do not claim that this verifies the Atto 16-actor pool, a 64-slot admission ceiling, 5-second deadline enforcement, actor heap/stack isolation, supervisor restart, or high-load throughput. Those await actual independently attested Atto execution.
These are correctness/stability checks, not performance benchmarks, and test only a tiny HTTP endpoint rather than Phoenix feature parity.
