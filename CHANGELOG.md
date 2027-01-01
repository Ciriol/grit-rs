# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(see `RELEASING.md` for the release procedure).

## [Unreleased]

## [5.0.0] - 2027-01-01

### Added

- **Flexible date roots, categories and timed meetings**: bounded year, ISO
  week, exact-day and sub-day instant stamps are explicit date roots persisted
  through `node_kind` metadata. Tasks named `2026` or `2026-W03` remain ordinary
  tasks, while real flexible roots stay protected by `DateRooted`.
- **New link roles**: `occurrence` allows multiple date parents; `start`/`end`
  describe a meeting on one day with validated instant order. Existing
  `declared`/`due` cardinality and interval behavior are preserved.
- **Enriched add in CLI and TUI**: `add --due DAY --at INSTANT --until INSTANT
  --category NAME`, plus a sequential TUI form (name → due → start → end →
  category). A graph preflight rejects role errors, duplicate links and
  category diamonds before the first write. The selected TUI parent is kept;
  `today` is only the no-selection fallback.
- **Flexible agenda/calendar rendering**: weeks, years and instants are
  projected onto calendar days with per-day descendant deduplication. Tree
  badges expose occurrence/start/end roles and agenda rows annotate meeting
  times. Categories are reusable across dates; tasks below a shared category
  intentionally share completion state.

### Changed

- Upgraded `mirt-core` 0.17.0 → **0.18.0** and migrated grit-rs to its new
  graph API: adjacency now lives in `Graph` (`parents(id)` / `children(id)`)
  instead of `Node` payloads, component merges copy links explicitly, and the
  date helpers expose their new fallible `Result` API (interactive callers use
  the explicit `today_or_utc` fallback). **Breaking for users of
  the public `grit-rs-core` re-exports**: downstream code using `Node.parents`,
  `Node.children`, `Node::is_root/is_leaf`, or the old infallible date helpers
  must migrate. The public `Graph` now also uses grit's explicit `Node`
  payload: date-root identity comes from a payload marker and `node_kind`
  metadata, not from mirt's widened name predicate. Semantic-zoom names such
  as `2026` or `2026-W03` therefore remain valid ordinary task names, while
  actual flexible date roots stay protected by `DateRooted`. Downstream users
  of the public payload/graph types must migrate to this explicit marker.
  Flat-file JSON keeps the five-field node payload and restores flexible
  date-root markers from metadata; binaries predating the mirt 0.18 migration
  remain downgrade-incompatible.

### Fixed

- Configuration files are created with mode `0600` and have permissions
  enforced on the open file descriptor **before** truncation or writing. A
  permission failure no longer exposes newly written credentials or destroys
  the previous contents; existing loose files are tightened as well.
- `lsd` resolves every explicit date root independently instead of printing the
  first node of a cross-linked component repeatedly; due days and meeting
  instants now appear with their own names and ids.
- Flexible interval projection uses checked day arithmetic at the supported
  calendar boundaries instead of risking overflow.
- Combined `postgres`+`mysql` cargo features build: the MySQL row conversion
  was compiled out while the MySQL branch remained (`remote.rs`, E0308).
- Connection errors and `UnsupportedBackend` no longer leak `user:pass@`
  credentials from connection URLs (`redact_url`).
- Config file is written with 0600 permissions on Unix (`write_private`).
- CI (stable job only — sqlx 0.9 needs Rust ≥ 1.94): guard step running
  `cargo test -p grit-rs-core --features postgres,mysql`.

### Documentation

- `--lang` help lists `ja`; quick-start tree matches the actual commands
  (Bread/Milk under Get groceries, verified against the real binary).
- SECURITY.md: supported versions (5.x) and private vulnerability reporting
  (GitHub Security Advisories, not public issues).
- `docs/references.md`: arXiv:1407.5011 authorship (Dahlgaard/Knudsen/Rotbart,
  not Fraigniaud — 0909.2733 is Fraigniaud & Korman), algorithms attributed to
  mirt-core, arXiv:1709.05709 re-scoped to its actual subject (replica
  placement, not diamond detection).
- README (EN/FR): PostgreSQL/MySQL backends marked experimental, not exposed
  in the published binary, not recommended for a real database.

## [4.5.0] - 2026-12-29

### Added

- **Declared/due link roles & interval agenda** (issue #62): a task can be
  « declared » on day X (parent link, role `declared`) and « due » on day Y
  (role `due`), X ≤ Y validated at link creation (at most one declared + one
  due per task, localized error otherwise). The task appears in every day of
  [X, Y]: on the bounds as a direct descendant (usual open/total counters),
  on strict intermediate days as an agenda annotation (« dont N en cours
  (échéance JJ/MM) · #id ») and as dim `○` calendar markers; the due day
  carries a `◆` calendar marker and an « (échéance) » agenda marker. Roles
  live in the schema v2 `meta` table (key `link_role:<origin>:<dest>`): no
  migration, interop with the Go original preserved, orphan keys cleaned up
  on unlink/move/remove, roles follow moved links. CLI: `link --role
  declared|due` (default `due` when the task already has a declaration, else
  `declared`; `add -p <date>` = `declared`) and `stat` prints the role-tagged
  dates. TUI: extended `⇄` tree badge (explicit roles in wide panels, compact
  `⇄ JJ/MM→JJ/MM` in narrow ones, view date excluded so the tree of day Y
  shows only the other date).
- **Multi-parent badge in the tree view** (issue #59): a dim `⇄ N` badge
  surfaces DAG relations without opening the graph mod.
- **Week strip calendar under 90 columns** (issue #60): the month grid folds
  into a 7-day strip in narrow terminals.
- **Centered mod tabs, view node moved left in the header** (issue #60).

### Changed

- **Calendar day cells unboxed, agenda progress bars dimmed** (issue #61):
  day cells render without borders (`●` dots for open tasks, root-color fill
  kept), agenda bars and counters are dim and right-aligned.

### Fixed

- **Footer hints filtered to terminal width** (issue #57): hints are dropped
  from the tail instead of overflowing narrow terminals.

## [4.4.0] - 2026-12-21

### Added

- **Cursor-based editing in TUI text input overlays** (new child / new root /
  rename / alias / filter / import / view / db path): the fields now have a
  real cursor — `←`/`→` move it, `Home`/`End` jump to the bounds, `Backspace`
  deletes before the cursor and `Del` deletes under it, typed characters are
  inserted at the cursor. Prefilled fields (rename, alias, filter) can now be
  edited in place without clearing them first. New help line + locale key
  `tui-help-edit-cursor` (en/fr).

### Changed

- Upgraded `mirt-core` 0.6.0 → **0.14.1** (backward compatible for grit-rs,
  no code change needed: grit-rs only uses the stable public API and the
  `Graph<DateRooted<Multitree>>` alias; the 0.7.0 `Constraints::check_link`
  signature change does not affect it since grit-rs implements no custom
  constraint). Brings `remove_node`, `dag_longest_path`, incremental transitive
  closure, `DateRange`/`parse_date_flexible`, `entropy`,
  `topological_generations`, `to_dot`, `to_graphml`, `to_node_link_json`,
  `lexicographical_topological_sort`, `edge_weight_mut` and the security /
  robustness hardening of 0.14.x.
- Upgraded `mirt-core` 0.1.0 → **0.6.0** (backward compatible for grit-rs):
  - `Graph::nodes` is now private → all direct field accesses replaced by the
    public API (`nodes()`, `get`/`get_mut`, `add_node`, `filter`); the TUI graph
    view pruning now uses `Graph::filter` instead of manual node removal.
  - `Status`, `SortMode` and `LinkError` are `#[non_exhaustive]` → wildcard
    match arms added (unknown variants behave like `Inactive`/`Name`); new
    locale key `err-link-unknown` (en/fr) for the `LinkError` fallback.
  - The « date nodes stay rooted » rule is opt-in since mirt-core 0.5:
    `grit_rs_core::model::Graph` is now a concrete alias
    `Graph<DateRooted<Multitree>>`, shadowing the glob re-export.

## [4.3.0] - 2026-12-18

### Changed

- **Multitree model extracted to `mirt-core` 0.1.0** (new standalone library,
  MIRT = Multitree Is a Recursive Tree, https://github.com/Ciriol/mirt):
  `grit-rs-core` now depends on `mirt-core` and re-exports it
  (`model`, `date`, `random`, `sort` are thin re-export shims), so the public
  API of `grit-rs-core` is unchanged (backward compatible). Validation and
  link-error messages stay localized (Fluent) via wrappers in the `model`
  shim; `StoreError::Link` maps `mirt_core::model::LinkError` to the
  `err-link-*` locale keys. Constraint generalization (trait `Constraints`)
  is planned in `mirt-core` 0.2.0.
- **Breaking (internal API)**: replaced `chrono` with the `time` crate across the
  workspace (security advisories RUSTSEC-2026-0543 / RUSTSEC-2023-0071, issue #31).
  New `grit_rs_core::date` module wraps `time` and re-exports the date helpers
  (`parse_date`, `format_date`, `today`, `day_bounds`, …). No behavior change.
  `chrono` remains only as a *transitive* dependency of `icalendar 0.17` (latest
  published); the cargo-deny RUSTSEC ignores therefore stay in place.

### Fixed

- **RUSTSEC-2023-0071 / CVE-2023-49092 (Dependabot alert #2)**: upgraded `sqlx`
  0.8 → 0.9 in `grit-rs-core`. sqlx-mysql 0.9 makes `rsa` an *optional*
  dependency (off by default), so the vulnerable `rsa 0.9.x` no longer appears
  in `Cargo.lock` at all. The now-obsolete `--ignore RUSTSEC-2023-0071` was
  removed from the CI `audit` job. Note: sqlx 0.9 requires rustc 1.94, so the
  optional `postgres`/`mysql` server backends now need Rust ≥ 1.94 (the default
  SQLite build keeps MSRV 1.89). sqlx 0.9 also requires dynamic SQL strings to
  be wrapped in `sqlx::AssertSqlSafe` (done in `remote.rs`; queries only contain
  internal placeholders).


## [4.2.0] - 2026-12-13

### Added

- Server backends **PostgreSQL / MySQL** behind the cargo features `postgres` /
  `mysql` of `grit-rs-core` (`--backend postgres --db postgres://…`).
  `RemoteStore` keeps an in-memory store and mirrors every write to the server
  as a transactional snapshot; schema auto-created on connect. Live CI tests
  with service containers remain future work (milestone stockage-3).


## [4.1.0] - 2026-12-13

### Added

- New **flat-file backend** (`--backend flat`): the whole multitree persisted as
  one JSON file (atomic writes), git-friendly. `FlatFileStore` implements the
  `Storage` trait over an in-memory store.
- New command `grit-rs migrate --to-backend NAME --to-db PATH` to convert
  between backends (sqlite ↔ flat), preserving nodes, links, UIDs and metadata.
- `Storage` trait gains `meta_all` and `replace_all`; `Store::replace_all`
  rewrites the whole database in one transaction.


## [4.0.0] - 2026-12-13

### Breaking

- `App` now holds a `Box<dyn Storage>` instead of the concrete SQLite `Store`;
  a new `Storage` trait (`grit-rs-core::store::Storage`) abstracts the
  backend. `UiPlugin::run` takes a `BackendConfig` instead of a bare path.
- New global options: `--backend` (env `GRIT_BACKEND`), `--readonly`
  (env `GRIT_READONLY`), config file `~/.config/grit/config.toml`
  (priority: CLI > env > config > defaults). `--readonly` opens the database
  without modifying it — a v1 (Go upstream) database is read via an
  in-memory copy and never migrated on disk.

### Added

- `Store::open_with(path, OpenMode)` — ReadWrite migrates v1→v2 in place,
  ReadOnly never touches the file; writes on a read-only store fail with
  `StoreError::ReadOnly`.
- `grit-rs-core::config::{Config, BackendConfig}`.
- TUI settings: new rows **Storage backend**, **Read-only**, and an editable
  **Database file** row; connection params are persisted to the config file
  (not the DB `meta`), applied at next launch.


## [3.1.0] - 2026-12-13

### Added

- Multitree query API in `grit-rs-core` (milestone "core-multitree P1"):
  `is_ancestor`, `paths_between` (unique path in a multitree — Kirsh, CHI'94;
  arXiv:2208.04216), `lowest_common_ancestor` (Aho-Hopcroft-Ullman 1973),
  `common_ancestors`, `depth`, `height`, `subtree_size`.
- Structure manipulation (P2, Furnas & Zacks CHI'94): `induced_subtree`,
  `filter`, `duplicate_subtree`, `diff_subtrees`.
- Validation/ops (P3): `topological_order`, `transitive_reduction`,
  `check_invariants` (arXiv:1709.05709), `meld` (Demaine, confluent tries),
  `random::random_multitree` (arXiv:2110.08876), and the `grit-rs doctor` CLI
  command.
- `canonical_hash` (P4, 1-WL colour refinement, arXiv:2208.04216).
- `docs/references.md` lists all cited scientific sources.


## [3.0.0] - 2026-12-13

### Breaking

- `grit-rs-tui` no longer exposes `anyhow` in its public API: `grit_rs_tui::run`
  now returns `Result<(), grit_rs_core::plugin::PluginError>` (thiserror), like
  the rest of the published libraries. `anyhow` remains only in the `grit-rs`
  binary, at the application boundary. The `anyhow` dependency was removed from
  `grit-rs-tui` and `grit-rs-cli`.

## [2.8.0] - 2026-12-13

### Added

- `grit-rs gtui all` now lays out roots in **two columns**: non-date roots on
  the left, date nodes on the right in chronological order from the bottom up
  (newest at the top).

## [2.7.1] - 2026-12-13

### Fixed

- `grit-rs gtui` export no longer fails in graph-tui with "the text does not
  fit the box" on long task names: boxes auto-widen (up to 60 columns) and long
  labels word-wrap on up to 3 lines.

## [2.7.0] - 2026-12-17

### Added

- `grit-rs dot all` / `grit-rs gtui all`: whole-database exports (DOT and
  graph-tui native `.gtui` v11) for use with graph-tui.
- TUI mods (dashboard/graph settings) and tabbed header.

### Fixed

- CI `deny` job compatible with cargo-deny 0.22.

[Unreleased]: https://github.com/Ciriol/grit-rs/compare/v5.0.0...HEAD
[5.0.0]: https://github.com/Ciriol/grit-rs/compare/v4.5.0...v5.0.0
[4.5.0]: https://github.com/Ciriol/grit-rs/compare/v4.4.0...v4.5.0
[4.4.0]: https://github.com/Ciriol/grit-rs/compare/v4.3.0...v4.4.0
[4.3.0]: https://github.com/Ciriol/grit-rs/compare/v4.2.0...v4.3.0
[4.2.0]: https://github.com/Ciriol/grit-rs/compare/v4.1.0...v4.2.0
[4.1.0]: https://github.com/Ciriol/grit-rs/compare/v4.0.0...v4.1.0
[4.0.0]: https://github.com/Ciriol/grit-rs/compare/v3.1.0...v4.0.0
[3.1.0]: https://github.com/Ciriol/grit-rs/compare/v3.0.0...v3.1.0
[3.0.0]: https://github.com/Ciriol/grit-rs/compare/v2.8.0...v3.0.0
[2.8.0]: https://github.com/Ciriol/grit-rs/compare/v2.7.1...v2.8.0
[2.7.1]: https://github.com/Ciriol/grit-rs/compare/v2.7.0...v2.7.1
[2.7.0]: https://github.com/Ciriol/grit-rs/compare/v2.6.1...v2.7.0
