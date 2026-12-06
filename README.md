<h1 align="center">grit-rs</h1>

<p align="center"><i>English version — <a href="README.fr.md">version française</a></i></p>

<p align="center">
  <b>Multitree-based personal task manager — reimplemented in Rust, with a TUI</b><br>
  <i>Port of <a href="https://github.com/climech/grit">grit</a> (Go, by climech)</i>
</p>

<p align="center">
  <a href="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml"><img src="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/grit-rs"><img src="https://img.shields.io/crates/v/grit-rs?label=crates.io" alt="crates.io"></a>
  <a href="https://github.com/Ciriol/grit-rs/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.99+-orange?logo=rust" alt="Rust"></a>
</p>

Tasks are the nodes of a **DAG** (parent → child): a node can have several
parents (cross-links), but no cycles and no "diamonds". **Date nodes**
(`YYYY-MM-DD`) are self-managed roots that schedule tasks over time. Statuses
propagate: checking a task checks its whole subtree, and a parent becomes `[x]`
when all its children are (`[~]` otherwise).

- **Interactive TUI** (ratatui) launched by default: a **3-pane dashboard** —
  tree top-left (with the **undated root nodes** below a separator), agenda
  bottom-left, calendar on the right over the full height — with vim
  navigation, one-key check, cross-links, **click on a date to load that
  day's tree**, **fig2-style graph view** (`w`)…
- **iCal import (RFC 5545)**: `grit-rs ical import` (file, directory or stdin)
  imports VTODO/VEVENT from Google/Apple/Thunderbird… as grit tasks, with
  UID-based upsert
- **CLI faithful** to the original Go tool + additions from its issues (see below)
- **SQLite storage**: `nodes`/`links` tables identical to upstream
  (`graph.db` v1 is read and automatically migrated to v2 on open:
  `node_uid` column for iCal, `meta` table for UI state)
- **Graph view** of the sub-DAG in ASCII (`graph`) or Graphviz (`dot`)
- Zero system dependencies: SQLite compiled from source (`rusqlite/bundled`)

## Installation

```sh
cargo install grit-rs        # from crates.io (binaries also in the GitHub releases)
cargo binstall grit-rs       # prebuilt binary, if installed
# or from source:
cargo build --release        # -> target/release/grit-rs
```

The [GitHub releases](https://github.com/Ciriol/grit-rs/releases) publish
prebuilt archives (`grit-rs-vX.Y.Z-<target>.tar.gz` / `.zip`: Linux
x86_64/aarch64, Windows x86_64, macOS x86_64/arm64) via GitHub Actions, plus
crates.io publishing. CI: `fmt` + `clippy -D warnings` + `cargo test` + release
build on every push.

## Quick start

```console
$ grit-rs add "Take out the trash"
(1) -> (2)
$ grit-rs add "Do the laundry"
(1) -> (3)
$ grit-rs add "Get groceries"
(1) -> (4)
$ grit-rs add -p 4 Bread
(4) -> (5)
$ grit-rs add -p 4 Milk
(4) -> (6)
$ grit-rs check 2
$ grit-rs tree
[~] 2026-12-03 (1)
 ├──[ ] Do the laundry (3)
 │   ├──[ ] Bread (5)
 │   └──[ ] Milk (6)
 ├──[ ] Get groceries (4)
 └──[x] Take out the trash (2)
```

With no argument, `grit-rs` opens the **TUI**: today's tree / agenda on the
left, calendar on the right (click a calendar date to load that day's tree).
The graph view of the same tree (`w` in the TUI, or `grit-rs graph`):

```
╭──────────────╮              ╭──────────────────────╮      ╭─────────╮
│2026-12-03 (1)┼──────┼───────▶Take out the trash (2)│┼─────▶Bread (5)│
╰──────────────╯      │       ╰──────────────────────╯│     ╰─────────╯
                      │       ╭──────────────────╮    │     ╭────────╮
                      ┼───────▶Do the laundry (3)┼────┼────▶Milk (6)│
                      │       ╰──────────────────╯          ╰────────╯
```

## Commands

| Command | Description |
|---|---|
| `grit-rs` / `tui` | TUI on today's tree |
| `add [-p PRED \| -r] [-a ALIAS] NAME...` | new task (under PRED, default today) / root / alias |
| `tree [-i] [-u] [-C] [--progress] [NODE]` | tree; `-i` sort by id, `-u` unfinished first, `-C` hide checked, `--progress` prune checked subtrees |
| `ls [NODE\|all]` | children of a node (default: undated roots); `all` = every node (`*` = root) |
| `find TEXT` | search by name (case-insensitive) |
| `lsd` | date nodes |
| `check` / `uncheck NODE...` | check / uncheck (automatic propagation) |
| `link ORIGIN TARGETS...` / `unlink ORIGIN TARGET` | cross-links |
| `move NODE ORIGIN TARGET` | move a node from one parent to another |
| `rename NODE NAME...` | rename |
| `alias ID ALIAS` / `unalias ID` | alias |
| `remove [-r] [-v] NODE...` | remove (recursively) |
| `import [-p PRED \| -r] [FILE]` | import indented lines (default: stdin) |
| `ical import FILE\|DIR\|-` | **import iCal (RFC 5545)**: VTODO/VEVENT → tasks under their `DUE`/`DTSTART` date (created if needed), `STATUS:COMPLETED` → checked, upsert by `UID` (never deletes); directory = recursive, `.ics` only. Summary created/updated/unchanged/skipped + warnings |
| `export [-i] [NODE]` | export the tree as indented lines (inverse of `import`) |
| `graph [NODE]` | sub-DAG as an ASCII graph (upstream `fig2.png` style) |
| `dot [NODE]` | Graphviz DOT export → `grit-rs dot x \| dot -Tpng -o fig.png` |
| `stat NODE` | node info (neighbors, status, progress, dates) |
| `completions bash\|zsh\|fish\|...` | shell completions |
| `backup [DEST]` | hot SQLite backup (default `<db>.bak`) |

A node is selected by its **id** (`(42)`), its **date** (`2020-11-10`) or its
**alias**. Global options: `--db PATH` (or env `GRIT_DB`) for the database
(default `$XDG_CONFIG_HOME/grit/graph.db` if set, else
`~/.config/grit/graph.db` like the original — XDG honored even on macOS), and
`--lang en|fr` (or env `GRIT_LANG`) for the UI language — default: `LC_ALL` /
`LC_MESSAGES` / `LANG`, else English. Messages are localized with Mozilla
Fluent (`locales/en.ftl`, `locales/fr.ftl`, embedded in the binary; English is
the fallback).

## TUI key bindings

| Key | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `g`/`G`, `Ctrl-d`/`Ctrl-u` | navigation |
| `h`/`←`, `l`/`→`, `Enter` | fold / unfold |
| `space` or `x` | check / uncheck |
| `a` / `A` | add a child / a root |
| `r`, `e` | rename, alias (empty = remove) |
| `L` then `Enter` on the target | create a link from the selection |
| `u` then `Enter` on the target | remove a link |
| `m` then `Enter` on the new parent | move the selection |
| `w` | **graph view** full screen of the sub-DAG (fig2 style): `j/k` node, `←/→/PgUp/PgDn` pan, `space` check, `Enter` view in the tree, `w`/Esc back |
| `Tab` / `c` | switch pane (tree → calendar → agenda); `c` = calendar pane directly |
| *mouse click* | click a calendar date = load that day's tree; click an agenda row = same; click in the tree = select the task |
| calendar pane | cell = `open/total` of the day's **subtree**: `←/→/h/l` ±1 d, `↑/↓/j/k` ±7 d, `[`/`]` ±1 month, `t` today, `W` Mon/Sun week start (persisted), `Enter` loads the day, `a` adds under that day |
| agenda pane | `j/k`/arrows = selection, `Enter` loads the day (window: 30 days from the displayed date) |
| `d` / `D` | delete (recursively) with confirmation |
| `i` | import an indented-lines file |
| `t`, `T`, `,`/`.` | date list, today, previous/next day |
| `v` | view a node (id, date or alias) |
| `C` | hide/show checked tasks |
| `O` | sort: name → id → status |
| `s`, `/`, `:` | stat panel, filter, command palette |
| `?`, `Esc`, `q` | help, cancel, quit |

Rendering faithful to the original: `├── └── │  `, dotted `├··` for
multi-parent nodes, `[ ]`/`[~]`/`[x]`/`[*]` (`[*]` = completed on a day other
than the displayed date), natural sort of children.

## Features from climech/grit issues/PRs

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

## Compatibility with the original

Storage is a **SQLite** file whose `nodes`/`links` tables are those of the Go
grit (`~/.config/grit/graph.db`): upstream v1 databases are **automatically
migrated to v2** on open (`node_uid`, `meta` added, `PRAGMA user_version = 2`)
— round-trip interop with the Go binary was verified in v1 in both
directions. Being a single file, the database is easy to back up and sync:
`grit-rs backup` (online SQLite backup API) or `rclone`/`syncthing` on the
file ([#25](https://github.com/climech/grit/issues/25)).

## Development

```sh
cargo test                 # 76 tests (65 unit + 11 end-to-end CLI)
cargo clippy --all-targets  # 0 warnings
cargo fmt --check
```

```
src/
├── model.rs     — in-memory multitree: nodes, links, validation (cycles/diamonds), statuses, backprop
├── store.rs     — SQLite (v2 schema: upstream v1 + node_uid/meta, auto-migration), transactions, BFS graph, calendar stats
├── app.rs       — business logic: selectors (id/date/alias), commands, import
├── ical.rs      — iCal RFC 5545 import (VTODO/VEVENT -> tasks, UID upsert)
├── text.rs      — text tree rendering (├── └── ├··, [x]/[*]/[~]), natural sort
├── graphviz.rs  — fig2-style graph view (ASCII layout) + DOT export
├── cli.rs       — clap subcommands
└── tui/         — ratatui TUI: tree, graph, calendar (month/agenda panes), navigation, editing, dates, palette, help
```

## License

[MIT](LICENSE) — same as upstream.
