# Source-provenance admission boundary

The Phoenix-style Atto demo can be developed from newly authored source and
open specifications. Until separate source-organization authorization is
recorded for the legacy private repository, do **not** copy its unmerged
private source trees, generated artifacts or history into this project.

The CI guard `tools/check-source-provenance.sh` mechanically rejects tracked
`*.ores` files, the `legacy-source/` and `upstream-private/` directories,
symbolic links, and submodules. The synthetic negative test exercises those
rules without importing any legacy material.

## Run

```sh
bash tools/test-source-provenance.sh
bash tools/check-source-provenance.sh
```

**Scope limit:** A file may be renamed, rewritten or copied into an allowed
path. This mechanical guard cannot establish its authorship or license.
Passing CI is not source-transfer permission, a security-incident resolution,
a compiled Atto demo, or proof of Phoenix equivalence. Independent approval
and separate runtime benchmark acceptance remain mandatory.
