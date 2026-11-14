# Migration and deprecation ledger — 2026-11-14

## Canonical identity

Destination: `atto-poc/atto-phoenix-demo.atto` (verified PRIVATE at initialization).
Legacy source: `ores-truffle-oreslang/oreslang-phoenix-server.ores` (PRIVATE).

Legacy `main` is only a documentation/source-policy bootstrap at commit `0467a6c009cfea25a2cbc110a3b7928bca66e34d`. Do not infer a runnable program from that branch.

Candidate HTTP Atto source: old [PR #20](https://github.com/ores-truffle-oreslang/oreslang-phoenix-server.ores/pull/20), head `690e8204b1e1ffd50e3140a1f92c3aefffbc8f8e`, with review stacks [#21](https://github.com/ores-truffle-oreslang/oreslang-phoenix-server.ores/pull/21) at `ed4268f069851ce9bdc19b57696ff1d5c46d098f` and [#22](https://github.com/ores-truffle-oreslang/oreslang-phoenix-server.ores/pull/22) at `60ec8b8d87a2dd7deb30acffbbef216434ab473e`. These are unmerged source candidates, **not** a verified native build.

The parallel old LiveView/WebSocket drafts are separate host references; importing them without distinguishing their host-only status or their Python testing components would violate our new native/Rust tooling policy.

## Security prerequisite

[Open P0 incident #22](https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/22) explicitly blocks exporting private source across organizations until independent source-org security approval. Ownership of both private repos is insufficient by itself. This bootstrap intentionally transfers **no private legacy source blobs**, full Git history, compiler artifacts, secrets or alternative-runner snapshots.

Before export: record independent approval, allowed source commit/tree, destination repo ID and visibility at transfer time, authorized parties, secret/log/cache retention, approved CI, and review status. Source repo ID and destination repo ID are different; never assume shared tokens.

## Reviewable transfer sequence (only AFTER approval)

1. Freeze source branch SHA and actual `commit.tree.sha`; list every path, blob SHA, mode and size; reject symlinks, submodules, LFS omissions and disallowed tooling.
2. Approve an explicit allowlist of `.atto` server/tests, CI evidence gates and docs. Quarantine legacy `.ores` and host-only LiveView prototypes rather than pretending they are native.
3. In this destination repo, create a **new private branch**. Copy permitted files as exact verified blob bytes/modes. Compare source and destination blob SHA per path (Git objects are content-addressed).
4. Convert stale `.oreslang/` metadata to canonical `.atto/` metadata only through reviewed changes. Preserve source branch commit and blob provenance in `docs/PROVENANCE.md`.
5. Native security and correctness checks use separately approved, pinned compiler and runtime identities. A PR checkout must not authorize itself to run on private trusted runners.
6. Merge after independent review + stepful CI. Then archive the old repo after moving/cross-linking open issues and PRs. The old repo must remain readable for history and attribution.

This draft PR establishes the destination, Phoenix reference and benchmark discipline. **Source migration is blocked**, not silently complete.
