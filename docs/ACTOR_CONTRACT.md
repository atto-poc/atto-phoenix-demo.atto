# Actor admission and supervisor contracts — reference model only

Source file: bench/actor_admission_model.rs, independently written Rust state-machine test model.

**Not Atto source:** these tests do not compile/execute any .atto guest, validate actor-owned heaps/stacks, or establish hard real-time guarantees.

Contract values modeled: 16 actor identities, 64 globally admitted exchanges, inclusive 16,384-byte text body cap and 5,000-ms logical deadline.
Every ticket is single-use with a generation; completed, cancelled, expired, or crashed-actor tickets may not be reused.
An actor panic invalidates only its own leases and posts a supervisor-priority CONTROL notice before ordinary notifications.
Actor restart advances its epoch. Other actor leases remain usable. Per-actor admissions may overlap unless that actor has serial semantics.

CI runs 12 independent Rust tests, including multi-threaded admission/release under a test mutex. These are **MODEL_ONLY** checks, not native Atto tests.

Actual Atto acceptance after independently authorized migration requires pinned compiler and application commit/tree provenance,
a native 65th-admission overload test, a 16-actor dispatch trace, cancellation and deadline reclamation, forged/stale handles,
concurrent receipt without breaking actor state sealing, true panic CONTROL notices, actor heap/stack isolation, and supervisor restart.

Until native execution exists, none of these runtime characteristics may be marked implemented or benchmarked.
