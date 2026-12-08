# Relation to the original Go tool

grit-rs started as a Rust port of [climech/grit](https://github.com/climech/grit) (Go). The CLI mirrors the original subcommands, and the features below come from its issues/PRs:

| grit-rs feature | Upstream issue / PR |
|---|---|
| `move` (move a node) | [#9](https://github.com/climech/grit/issues/9), [PR #32](https://github.com/climech/grit/pull/32) |
| `ls all`, `find` (search) | [#28](https://github.com/climech/grit/issues/28), [#6](https://github.com/climech/grit/issues/6), [PR #32](https://github.com/climech/grit/pull/32) |
| `add --alias` | [PR #32](https://github.com/climech/grit/pull/32) |
| `tree -i` / `-u` / `-C` / `--progress` (sorts and views) | [#23](https://github.com/climech/grit/issues/23), [#31](https://github.com/climech/grit/issues/31), [PR #33](https://github.com/climech/grit/pull/33), [PR #32](https://github.com/climech/grit/pull/32) |
| `export` (inverse of `import`) | [#36](https://github.com/climech/grit/issues/36) |
| `completions` (shell autocompletion) | [#8](https://github.com/climech/grit/issues/8) |
| `backup` + single-file sync (rclone/syncthing) | [#25](https://github.com/climech/grit/issues/25) |
| `XDG_CONFIG_HOME` honored everywhere (macOS included) | [#18](https://github.com/climech/grit/issues/18) |
| Windows/WSL builds without cgo, no mac panics | [#20](https://github.com/climech/grit/issues/20), [#21](https://github.com/climech/grit/issues/21), [#35](https://github.com/climech/grit/issues/35) |
| tab-robust import, clean errors on invalid links | [#1](https://github.com/climech/grit/issues/1), [#22](https://github.com/climech/grit/issues/22), [#30](https://github.com/climech/grit/issues/30) |
| "sub-projects" via `--db` (per-folder lists, git-versioned) | [#10](https://github.com/climech/grit/issues/10) |

Deliberately not taken: **diamonds** stay forbidden
([#12](https://github.com/climech/grit/issues/12), design invariant), and
**notes/weights** ([#6](https://github.com/climech/grit/issues/6),
[#7](https://github.com/climech/grit/issues/7)) — since interop with the Go
binary is no longer a constraint, the schema moved to **v2** (`node_uid`,
`meta`): `node_uid` stores each task's iCal UID (upsert on import, used by
`ical import` since v2.5.0; iCal export is still planned).

Storage is a **SQLite** file whose `nodes`/`links` tables are those of the Go
grit (`~/.config/grit/graph.db`): upstream v1 databases are **automatically
migrated to v2** on open (`node_uid`, `meta` added, `PRAGMA user_version = 2`)
— round-trip interop with the Go binary was verified in v1 in both
directions. Being a single file, the database is easy to back up and sync:
`grit-rs backup` (online SQLite backup API) or `rclone`/`syncthing` on the
file ([#25](https://github.com/climech/grit/issues/25)).
