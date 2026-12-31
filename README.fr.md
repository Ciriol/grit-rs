<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/assets/branding/grit-logo-reverse.svg">
    <img src="site/assets/branding/grit-logo.svg" alt="grit-rs" width="480">
  </picture>
</h1>

<p align="center"><b>Structured momentum — l’élan bien structuré.</b></p>

<p align="center"><i>Version française — <a href="README.md">English version</a></i></p>


<p align="center">
  <b>Gestionnaire de tâches personnel basé sur les multitrees — réimplémenté en Rust, avec TUI</b><br>
  <i>Port de <a href="https://github.com/climech/grit">grit</a> (Go, par climech)</i><br>
  <a href="https://ciriol.github.io/grit-rs/fr/"><b>Site web</b> (EN · FR · JA)</a> — panels, captures d'écran, référence des commandes
</p>

<p align="center">
  <a href="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml"><img src="https://github.com/Ciriol/grit-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/grit-rs"><img src="https://img.shields.io/crates/v/grit-rs?label=crates.io" alt="crates.io"></a>
  <a href="https://github.com/Ciriol/grit-rs/blob/master/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.89+-orange?logo=rust" alt="Rust"></a>
</p>

<p align="center">
  <img src="assets/tui-dashboard.png" alt="tableau de bord TUI de grit-rs" width="1350">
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
  **clic sur une date pour charger son arbre**. Le header affiche les onglets
  de mods (`dashboard` · `graph` · `settings`, actif surligné, `Tab` pour
  cycler) avec le nœud date du jour centré ; **graph** (`g`/`w`) et
  **settings** (`S`) sont des **mods** plein écran au-dessus du tableau de
  bord (`Échap`/`q` pour revenir)
- **Import iCal (RFC 5545)** : `grit-rs ical import` (fichier, dossier ou
  stdin) importe des VTODO/VEVENT de Google/Apple/Thunderbird… en tâches
  grit, avec upsert par UID
- **CLI** fidèle à l'original Go + ajouts issus de ses issues (voir
  [compatibilité](docs/compatibility.md))
- **Stockage SQLite** : tables `nodes`/`links` identiques à l'upstream
  (`graph.db` v1 lisible et migrée automatiquement en v2 à l'ouverture :
  colonne `node_uid` pour l'iCal, table `meta` pour l'état UI)
- **Backends de stockage** : SQLite par défaut, plus un fichier JSON plat
  (`--backend flat --db tasks.json`) ; `grit-rs migrate --to-backend
  flat --to-db tasks.json` déplace toute la base entre backends.
  Les serveurs PostgreSQL/MySQL existent dans `grit-rs-core` derrière les
  features cargo `postgres`/`mysql` mais sont **expérimentaux et non exposés
  dans le binaire publié** (écriture en snapshot complet, pas encore de tests
  CI live — milestone stockage-3) : déconseillés pour une base réelle
- **Vue graphe** du sous-DAG en ASCII (`graph`) ou Graphviz (`dot`) ; exports
  de **toute la base** : `grit-rs dot all > all.dot` et
  `grit-rs gtui all > all.gtui` (format natif graph-tui) pour naviguer dans tout
  le graphe de tâches avec [graph-tui](https://github.com/mixsoulgithub/graph-tui)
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
 ├──[ ] Get groceries (4)
 │   ├──[ ] Bread (5)
 │   └──[ ] Milk (6)
 └──[x] Take out the trash (2)
```

Sans argument, `grit-rs` ouvre la **TUI** : le tableau de bord (arbre du
jour / agenda à gauche, calendrier à droite — clic sur une date pour charger
son arbre), avec les mods **graph** (`g`/`w`) et **settings** (`S`) au-dessus
(`Tab` cycle les mods, voir les onglets du header). La vue graphe du même
arbre (`g` dans la TUI, ou `grit-rs graph`) :

```
╭──────────────╮              ╭──────────────────────╮      ╭─────────╮
│2026-12-03 (1)┼──────┼───────▶Take out the trash (2)│┼─────▶Bread (5)│
╰──────────────╯      │       ╰──────────────────────╯│     ╰─────────╯
                      │       ╭──────────────────╮    │     ╭────────╮
                      ┼───────▶Do the laundry (3)┼────┼────▶Milk (6)│
                      │       ╰──────────────────╯          ╰────────╯
```

Exporter **toute la base** en graphe et l'ouvrir dans
[graph-tui](https://github.com/mixsoulgithub/graph-tui) (qui importe le
Graphviz `.dot` et son format natif `.gtui`) :

```console
$ grit-rs dot all > graph.dot    # DOT Graphviz, toutes les racines + nœuds date
$ grit-rs gtui all > graph.gtui  # format natif graph-tui (couleurs de statut)
$ graph-tui graph.gtui           # navigation pan/zoom dans le terminal
```

## Documentation

- [Commandes : référence CLI complète](docs/commands.md)
- [TUI : tableau de bord et raccourcis](docs/tui.md)
- [Import iCal (RFC 5545)](docs/ical.md)
- [Lien avec l'outil Go original (issues/PR, compatibilité stockage)](docs/compatibility.md)
- [Développement : build, tests, architecture](docs/development.md)
- [Identité visuelle et assets de marque](docs/branding.fr.md)
- [Release : nomenclature de version et procédure de publication](RELEASING.md)
- [Références scientifiques du modèle multitree et des algorithmes](docs/references.md)

> Les docs détaillées (`docs/`) sont rédigées en anglais.

## Sources

git-rs s'appuie sur deux projets amont :

- **[grit](https://github.com/climech/grit)** — par **climech**
  (`https://github.com/climech/grit`) — le gestionnaire de tâches personnel
  original basé sur les multitrees, écrit en **Go**. grit-rs en est le port
  Rust : même modèle de données, même stockage SQLite (schéma v1 lisible),
  CLI fidèle aux commandes originales.
- **[graph-tui](https://github.com/mixsoulgithub/graph-tui)** — par
  **mixsoulgithub** (`https://github.com/mixsoulgithub/graph-tui`) — éditeur /
  visualiseur de graphes dans le terminal (Rust + ratatui). Utilisé via ses
  formats d'import : `grit-rs dot all` (Graphviz `.dot`) et
  `grit-rs gtui all` (`.gtui` natif) exportent toute la base grit-rs pour
  la naviguer dans graph-tui.

### Références scientifiques

Le modèle de données multitree et les algorithmes de `grit-rs-core` s'appuient
sur la littérature scientifique — voir [docs/references.md](docs/references.md) :

- **Furnas & Zacks (1994)**, *Multitrees: Enriching and Reusing Hierarchical
  Structure*, CHI'94 — l'article fondateur sur les multitrees (cité par grit).
- **Kirsh (1994)**, *Celebrating Interdependence*, CHI'94 — définition formelle :
  les descendants *et* les ancêtres d'un nœud induisent un arbre ; chemin dirigé
  unique entre deux nœuds comparables.
- arXiv:2208.04216 (requêtes de chemins), arXiv:1709.05709 (diamants),
  arXiv:1407.5011 (étiquetage d'ancêtres), arXiv:2110.08876 (multitrees
  aléatoires), Aho-Hopcroft-Ullman 1973 (LCA), Demaine et al. (tries persistantes
  confluentes, `meld`).

## Licence

[MIT](LICENSE) — comme l'upstream.
