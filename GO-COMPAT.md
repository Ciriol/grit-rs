# Go compatibility trace — branch `v1.1-go-compat`

This branch is pinned at tag **v1.1.0** (`cbda8cb`) and protected against
force-pushes and deletion. It is the **last state whose SQLite schema is
100 % compatible with the original Go application** (`climech/grit`):

- `PRAGMA user_version = 1`, tables `nodes` / `links` exactly as upstream,
  database at `~/.config/grit/graph.db`.
- Round-trip interop with the compiled Go binary (`grit` from
  `climech/grit`) was verified in **both directions** on this state
  (base written by Go, read/modified by grit-rs, and vice versa).

From **v2.0.0** on, `master` migrates databases to `user_version = 2`
(adds a nullable `node_uid` column and a `meta` table) on open — the Go
binary refuses those databases. This branch therefore remains the reference
for anyone who must keep sharing a `graph.db` with the original Go tool.

See the `grit-rs Vault` notes (`01 - Vue d'ensemble`, `05 - Tests et
benchmarks`, `06 - Décisions`) for the full history of this decision
(2026-12-03: interop verified; 2026-12-06: interop no longer a constraint,
schema v2 accepted).
