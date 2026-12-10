<h1 align="center">grit-rs</h1>

<p align="center"><i>Version française — <a href="README.md">English version</a></i></p>


<p align="center">
  <b>Gestionnaire de tâches personnel basé sur les multitrees — réimplémenté en Rust, avec TUI</b><br>
  <i>Port de <a href="https://github.com/climech/grit">grit</a> (Go, par climech)</i>
</p>

<p align="center">
  <a href="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml"><img src="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/grit-rs"><img src="https://img.shields.io/crates/v/grit-rs?label=crates.io" alt="crates.io"></a>
  <a href="https://github.com/Ciriol/grit-rs/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.99+-orange?logo=rust" alt="Rust"></a>
</p>

<p align="center">
  <img src="assets/tui-dashboard.png" alt="tableau de bord TUI de grit-rs" width="990">
</p>

Les tâches sont les nœuds d'un **DAG** (parent → enfant) : un nœud peut avoir
plusieurs parents (liens croisés), mais pas de cycles ni de « diamants ». Les
**nœuds date** (`YYYY-MM-DD`) sont des racines auto-gérées qui planifient les
tâches dans le temps. Les statuts se propagent : cocher une tâche coche tout
son sous-arbre, et un parent devient `[x]` quand tous ses enfants le sont
(`[~]` sinon).

- **TUI interactive** (ratatui) lancée par défaut : **tableau de bord à 3
  panneaux** — arbre en haut à gauche (avec les **racines sans date** en
  dessous d'un séparateur), agenda en bas à gauche, calendrier à droite sur
  toute la hauteur — avec navigation vim, check en un appui, liens croisés,
  **clic sur une date pour charger son arbre**, **vue graphe façon fig2**
  (`w`)…
- **Import iCal (RFC 5545)** : `grit-rs ical import` (fichier, dossier ou
  stdin) importe des VTODO/VEVENT de Google/Apple/Thunderbird… en tâches
  grit, avec upsert par UID
- **CLI** fidèle à l'original Go + ajouts issus de ses issues (voir
  [compatibilité](docs/compatibility.md))
- **Stockage SQLite** : tables `nodes`/`links` identiques à l'upstream
  (`graph.db` v1 lisible et migrée automatiquement en v2 à l'ouverture :
  colonne `node_uid` pour l'iCal, table `meta` pour l'état UI)
- **Vue graphe** du sous-DAG en ASCII (`graph`) ou Graphviz (`dot`)
- Zéro dépendance système : SQLite compilé depuis la source (`rusqlite/bundled`)

## Installation

```sh
cargo install grit-rs        # depuis crates.io (binaires aussi dans les releases GitHub)
cargo binstall grit-rs       # binaire précompilé, si installé
# ou depuis les sources :
cargo build --release        # -> target/release/grit-rs
```

Archives précompilées pour Linux/Windows/macOS publiées sur les
[releases GitHub](https://github.com/Ciriol/grit-rs/releases) via GitHub
Actions, plus publication crates.io.

Des paquets système sont aussi construits à chaque release (non signés pour
l'instant) : `.deb` et `.rpm` (amd64/arm64, via [nfpm](packaging/nfpm.yaml))
pour Linux, `.msi` (x86_64, via WiX v3 + `packaging/grit-rs.wxs`) pour Windows :

```sh
sudo dpkg -i grit-rs_<version>_amd64.deb     # Debian/Ubuntu
sudo rpm -i grit-rs-<version>-1.x86_64.rpm   # Fedora/RHEL/openSUSE
# Windows : exécuter grit-rs-<version>-x86_64.msi
```

## Démarrage rapide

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

Sans argument, `grit-rs` ouvre la **TUI** : tableau de bord arbre du jour /
agenda à gauche, calendrier à droite (clic sur une date du calendrier pour
charger l'arbre de ce jour). La vue graphe du même arbre (`w` dans la TUI,
ou `grit-rs graph`) :

```
╭──────────────╮              ╭──────────────────────╮      ╭─────────╮
│2026-12-03 (1)┼──────┼───────▶Take out the trash (2)│┼─────▶Bread (5)│
╰──────────────╯      │       ╰──────────────────────╯│     ╰─────────╯
                      │       ╭──────────────────╮    │     ╭────────╮
                      ┼───────▶Do the laundry (3)┼────┼────▶Milk (6)│
                      │       ╰──────────────────╯          ╰────────╯
```

## Documentation

- [Commandes : référence CLI complète](docs/commands.md)
- [TUI : tableau de bord et raccourcis](docs/tui.md)
- [Import iCal (RFC 5545)](docs/ical.md)
- [Lien avec l'outil Go original (issues/PR, compatibilité stockage)](docs/compatibility.md)
- [Développement : build, tests, architecture](docs/development.md)
- [Release : nomenclature de version et procédure de publication](RELEASING.md)

> Les docs détaillées (`docs/`) sont rédigées en anglais.

## Licence

[MIT](LICENSE) — comme l'upstream.
