<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/branding/grit-logo-reverse.svg">
    <img src="site/assets/branding/grit-logo.svg" alt="grit-rs" width="480">
  </picture>
</h1>

<p align="center"><b>Structured momentum.</b></p>

<p align="center"><i>English version — <a href="README.fr.md">version française</a></i></p>

<p align="center">
  <b>Multitree-based personal task manager — reimplemented in Rust, with a TUI</b><br>
  <i>Port of <a href="https://github.com/climech/grit">grit</a> (Go, by climech)</i><br>
  <a href="https://ciriol.github.io/grit-rs/"><b>Website</b> (EN · FR · JA)</a> — panels, screenshots, command reference
</p>

<p align="center">
  <a href="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml"><img src="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/grit-rs"><img src="https://img.shields.io/crates/v/grit-rs?label=crates.io" alt="crates.io"></a>
  <a href="https://github.com/Ciriol/grit-rs/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.89+-orange?logo=rust" alt="Rust"></a>
</p>

<p align="center">
  <img src="assets/tui-dashboard.png" alt="grit-rs TUI dashboard" width="1350">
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
  day's tree**. The header shows the mod tabs (`dashboard` · `graph` ·
  `settings`, active one highlighted, `Tab` to cycle) with today's date
  node centered; **graph** (`g`/`w`) and **settings** (`S`) are full-screen
  **mods** over the dashboard (`Esc`/`q` back)
- **iCal import (RFC 5545)**: `grit-rs ical import` (file, directory or stdin)
  imports VTODO/VEVENT from Google/Apple/Thunderbird… as grit tasks, with
  UID-based upsert
- **CLI** mirroring the original Go tool, plus additions from its issues (see
  [compatibility](docs/compatibility.md))
- **SQLite storage**: `nodes`/`links` tables identical to upstream
  (`graph.db` v1 is read and automatically migrated to v2 on open:
  `node_uid` column for iCal, `meta` table for UI state)
- **Storage backends**: SQLite by default, plus a flat JSON file
  (`--backend flat --db tasks.json`); `grit-rs migrate --to-backend
  flat --to-db tasks.json` moves the whole database between backends.
  PostgreSQL/MySQL servers exist in `grit-rs-core` behind the `postgres`/`mysql`
  cargo features but are **experimental and not exposed in the published
  binary** (full-snapshot writes, no live CI tests yet — milestone stockage-3):
  not recommended for a real database
- **Graph view** of the sub-DAG in ASCII (`graph`) or Graphviz (`dot`);
  whole-database exports: `grit-rs dot all > all.dot` and
  `grit-rs gtui all > all.gtui` (native graph-tui format) to navigate the
  entire task graph in [graph-tui](https://github.com/mixsoulgithub/graph-tui)
- Zero system dependencies: SQLite compiled from source (`rusqlite/bundled`)

## Installation

```sh
cargo install grit-rs        # from crates.io (binaries also in the GitHub releases)
cargo binstall grit-rs       # prebuilt binary, if installed
# or from source:
cargo build --release        # -> target/release/grit-rs
```

Prebuilt archives for Linux/Windows/macOS are published on the
[GitHub releases](https://github.com/Ciriol/grit-rs/releases) via GitHub
Actions, plus crates.io publishing.

System packages are also built on each release (unsigned for now):
`.deb` and `.rpm` (amd64/arm64, via [nfpm](packaging/nfpm.yaml)) for Linux,
`.msi` (x86_64, via WiX v3 + `packaging/grit-rs.wxs`) for Windows:

```sh
sudo dpkg -i grit-rs_<version>_amd64.deb     # Debian/Ubuntu
sudo rpm -i grit-rs-<version>-1.x86_64.rpm   # Fedora/RHEL/openSUSE
# Windows: run grit-rs-<version>-x86_64.msi
```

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
 ├──[ ] Get groceries (4)
 │   ├──[ ] Bread (5)
 │   └──[ ] Milk (6)
 └──[x] Take out the trash (2)
```

With no argument, `grit-rs` opens the **TUI**: the dashboard (tree / agenda
on the left, calendar on the right — click a calendar date to load that day's
tree), with the **graph** (`g`/`w`) and **settings** (`S`) mods on top
(`Tab` cycles the mods, see the header tabs). The graph view of the same tree
(`g` in the TUI, or `grit-rs graph`):

```
╭──────────────╮              ╭──────────────────────╮      ╭─────────╮
│2026-12-03 (1)┼──────┼───────▶Take out the trash (2)│┼─────▶Bread (5)│
╰──────────────╯      │       ╰──────────────────────╯│     ╰─────────╯
                      │       ╭──────────────────╮    │     ╭────────╮
                      ┼───────▶Do the laundry (3)┼────┼────▶Milk (6)│
                      │       ╰──────────────────╯          ╰────────╯
```

Export the **whole database** as a graph and open it in
[graph-tui](https://github.com/mixsoulgithub/graph-tui) (it imports Graphviz
`.dot` and its native `.gtui`):

```console
$ grit-rs dot all > graph.dot    # Graphviz DOT, all roots + date nodes
$ grit-rs gtui all > graph.gtui  # graph-tui native format (status colors)
$ graph-tui graph.gtui         # pan/zoom navigation in the terminal
```

## Docs

- [Commands: full CLI reference](docs/commands.md)
- [TUI: dashboard and key bindings](docs/tui.md)
- [iCal import (RFC 5545)](docs/ical.md)
- [Relation to the original Go tool (issues/PRs, storage compatibility)](docs/compatibility.md)
- [Development: build, tests, architecture](docs/development.md)
- [Visual identity and brand assets](docs/branding.md)
- [Releasing: versioning scheme and release procedure](RELEASING.md)
- [Scientific references for the multitree model and algorithms](docs/references.md)

## Sources

grit-rs builds on two upstream projects:

- **[grit](https://github.com/climech/grit)** — by **climech**
  (`https://github.com/climech/grit`) — the original multitree-based personal
  task manager, written in **Go**. grit-rs is a Rust port of it: same data
  model, same SQLite storage (v1 schema readable), CLI mirroring the
  original commands.
- **[graph-tui](https://github.com/mixsoulgithub/graph-tui)** — by
  **mixsoulgithub** (`https://github.com/mixsoulgithub/graph-tui`) — terminal
  graph editor/viewer (Rust + ratatui). Used via its import formats:
  `grit-rs dot all` (Graphviz `.dot`) and `grit-rs gtui all` (native `.gtui`)
  export the whole grit-rs database for navigation in graph-tui.

### Scientific references

The multitree data model and the algorithms in `grit-rs-core` are grounded in
the scientific literature — see [docs/references.md](docs/references.md):

- **Furnas & Zacks (1994)**, *Multitrees: Enriching and Reusing Hierarchical
  Structure*, CHI'94 — the founding paper on multitrees (cited by grit).
- **Kirsh (1994)**, *Celebrating Interdependence*, CHI'94 — formal definition:
  descendants *and* ancestors of any node induce a tree; unique directed path
  between comparable nodes.
- arXiv:2208.04216 (path queries), arXiv:1709.05709 (diamonds), arXiv:1407.5011
  (ancestry labeling), arXiv:2110.08876 (random multitrees), Aho-Hopcroft-Ullman
  1973 (LCA), Demaine et al. (confluent persistent tries, `meld`).

## License

[MIT](LICENSE) — same as upstream.
