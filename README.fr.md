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
- **CLI fidèle** à l'original Go + ajouts issus de ses issues (voir ci-dessous)
- **Stockage SQLite** : tables `nodes`/`links` identiques à l'upstream
  (`graph.db` v1 lisible et migrée automatiquement en v2 à l'ouverture :
  colonne `node_uid` pour l'export iCal, table `meta` pour l'état UI)
- **Vue graphe** du sous-DAG en ASCII (`graph`) ou Graphviz (`dot`)
- Zéro dépendance système : SQLite compilé depuis la source (`rusqlite/bundled`)

## Installation

```sh
cargo install grit-rs        # depuis crates.io (binaires aussi dans les releases GitHub)
cargo binstall grit-rs       # binaire précompilé, si installé
# ou depuis les sources :
cargo build --release        # -> target/release/grit-rs
```

Les [releases GitHub](https://github.com/Ciriol/grit-rs/releases) publient des
archives précompilées (`grit-rs-vX.Y.Z-<cible>.tar.gz` / `.zip` : Linux
x86_64/aarch64, Windows x86_64, macOS x86_64/arm64) via GitHub Actions, plus
la publication crates.io. CI : `fmt` + `clippy -D warnings` + `cargo test` +
build release à chaque push.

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

Sans argument, `grit-rs` ouvre la **TUI** : tableau de bord arbre du jour / agenda à gauche, calendrier à droite (clic sur une date du calendrier pour charger l'arbre de ce jour). La vue graphe
du même arbre (`w` dans la TUI, ou `grit-rs graph`) :

```
╭──────────────╮              ╭──────────────────────╮      ╭─────────╮
│2026-12-03 (1)┼──────┼───────▶Take out the trash (2)│┼─────▶Bread (5)│
╰──────────────╯      │       ╰──────────────────────╯│     ╰─────────╯
                      │       ╭──────────────────╮    │     ╭────────╮
                      ┼───────▶Do the laundry (3)┼────┼────▶Milk (6)│
                      │       ╰──────────────────╯          ╰────────╯
```

## Commandes

| Commande | Description |
|---|---|
| `grit-rs` / `tui` | TUI sur l'arbre du jour |
| `add [-p PRED \| -r] [-a ALIAS] NOM...` | nouvelle tâche (sous PRED, défaut aujourd'hui) / racine / alias |
| `tree [-i] [-u] [-C] [--progress] [NŒUD]` | arbre ; `-i` tri par id, `-u` non-faits d'abord, `-C` masque les cochés, `--progress` tronque les sous-arbres cochés |
| `ls [NŒUD\|all]` | enfants d'un nœud (défaut : racines hors dates) ; `all` = tous les nœuds (`*` = racine) |
| `find TEXTE` | recherche par nom (insensible à la casse) |
| `lsd` | nœuds date |
| `check` / `uncheck NŒUD...` | cocher / décocher (propagation auto) |
| `link ORIGINE CIBLES...` / `unlink ORIGINE CIBLE` | liens croisés |
| `move NŒUD ORIGINE CIBLE` | déplacer un nœud d'un parent à un autre |
| `rename NŒUD NOM...` | renommer |
| `alias ID ALIAS` / `unalias ID` | alias |
| `remove [-r] [-v] NŒUD...` | supprimer (récursivement) |
| `import [-p PRED \| -r] [FICHIER]` | importer des lignes indentées (défaut : stdin) |
| `ical import FICHIER\|DOSSIER\|-` | **importer iCal (RFC 5545)** : VTODO/VEVENT → tâches sous leur date `DUE`/`DTSTART` (créée si besoin), `STATUS:COMPLETED` → cochée, upsert par `UID` (jamais de suppression) ; dossier = récursif, `.ics` uniquement. Résumé créé/maj/inchangé/ignoré + warnings |
| `export [-i] [NŒUD]` | exporter l'arbre en lignes indentées (inverse d'`import`) |
| `graph [NŒUD]` | sous-DAG en graphe ASCII (style `fig2.png` de l'upstream) |
| `dot [NŒUD]` | export Graphviz DOT → `grit-rs dot x \| dot -Tpng -o fig.png` |
| `stat NŒUD` | infos d'un nœud (voisins, statut, progression, dates) |
| `completions bash\|zsh\|fish\|...` | autocomplétion shell |
| `backup [DEST]` | sauvegarde à chaud SQLite (défaut `<db>.bak`) |

Un nœud se désigne par son **id** (`(42)`), sa **date** (`2020-11-10`) ou son
**alias**. Options globales : `--db CHEMIN` (ou env `GRIT_DB`) pour la base
(défaut `$XDG_CONFIG_HOME/grit/graph.db` si posé, sinon
`~/.config/grit/graph.db` comme l'original — XDG honoré même sur macOS), et
`--lang en|fr` (ou env `GRIT_LANG`) pour la langue de l'interface — défaut :
`LC_ALL` / `LC_MESSAGES` / `LANG`, sinon anglais. Les messages sont localisés
avec Mozilla Fluent (`locales/en.ftl`, `locales/fr.ftl`, embarqués dans le
binaire ; l'anglais sert de repli).

## Raccourcis TUI

| Touche | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `g`/`G`, `Ctrl-d`/`Ctrl-u` | navigation |
| `h`/`←`, `l`/`→`, `Entrée` | plier / déplier |
| `espace` ou `x` | cocher / décocher |
| `a` / `A` | ajouter un enfant / une racine |
| `r`, `e` | renommer, alias (vide = supprimer) |
| `L` puis `Entrée` sur la cible | créer un lien depuis la sélection |
| `u` puis `Entrée` sur la cible | supprimer un lien |
| `m` puis `Entrée` sur le nouveau parent | déplacer la sélection |
| `w` | **vue graphe** plein écran du sous-DAG (style fig2) : `j/k` nœud, `←/→/PgUp/PgDn` pan, `espace` check, `Entrée` voir dans l'arbre, `w/Échap` retour |
| `Tab` / `c` | changer de panneau (arbre → calendrier → agenda) ; `c` = panneau calendrier directement |
| *clic souris* | clic sur une date du calendrier = charge l'arbre de ce jour ; clic sur une ligne d'agenda = idem ; clic dans l'arbre = sélectionne la tâche |
| panneau calendrier | cellule = `ouverts/total` du **sous-arbre** du jour : `←/→/h/l` ±1 j, `↑/↓/j/k` ±7 j, `[`/`]` ±1 mois, `t` aujourd'hui, `W` semaine lun/dim (persisté), `Entrée` charge le jour, `a` ajoute sous ce jour |
| panneau agenda | `j/k`/flèches = sélection, `Entrée` charge le jour (fenêtre : 30 jours depuis la date affichée) |
| `d` / `D` | supprimer (récursivement) avec confirmation |
| `i` | importer un fichier de lignes indentées |
| `t`, `T`, `,`/`.` | liste des dates, aujourd'hui, jour précédent/suivant |
| `v` | voir un nœud (id, date ou alias) |
| `C` | masquer/afficher les tâches cochées |
| `O` | tri : nom → id → statut |
| `s`, `/`, `:` | panneau stat, filtre, palette de commandes |
| `?`, `Échap`, `q` | aide, annuler, quitter |

Rendu fidèle à l'original : `├── └── │  `, pointillés `├··` pour les nœuds à
plusieurs parents, `[ ]`/`[~]`/`[x]`/`[*]` (`[*]` = fait un autre jour que la
date affichée), tri naturel des enfants.

## Fonctionnalités reprises des issues/PR de climech/grit

| Fonctionnalité grit-rs | Issue / PR upstream |
|---|---|
| `move` (déplacer un nœud) | [#9](https://github.com/climech/grit/issues/9), [PR #32](https://github.com/climech/grit/pull/32) |
| `ls all`, `find` (recherche) | [#28](https://github.com/climech/grit/issues/28), [#6](https://github.com/climech/grit/issues/6), [PR #32](https://github.com/climech/grit/pull/32) |
| `add --alias` | [PR #32](https://github.com/climech/grit/pull/32) |
| `tree -i` / `-u` / `-C` / `--progress` (tris et vues) | [#23](https://github.com/climech/grit/issues/23), [#31](https://github.com/climech/grit/issues/31), [PR #33](https://github.com/climech/grit/pull/33), [PR #32](https://github.com/climech/grit/pull/32) |
| `export` (inverse d'`import`) | [#36](https://github.com/climech/grit/issues/36) |
| `completions` (autocomplétion shell) | [#8](https://github.com/climech/grit/issues/8) |
| `backup` + synchro fichier unique (rclone/syncthing) | [#25](https://github.com/climech/grit/issues/25) |
| `XDG_CONFIG_HOME` honoré partout (macOS inclus) | [#18](https://github.com/climech/grit/issues/18) |
| builds Windows/WSL sans cgo, pas de panics mac | [#20](https://github.com/climech/grit/issues/20), [#21](https://github.com/climech/grit/issues/21), [#35](https://github.com/climech/grit/issues/35) |
| import robuste aux tabulations, erreurs propres sur liens invalides | [#1](https://github.com/climech/grit/issues/1), [#22](https://github.com/climech/grit/issues/22), [#30](https://github.com/climech/grit/issues/30) |
| « sous-projets » par `--db` (listes par dossier, versionnées git) | [#10](https://github.com/climech/grit/issues/10) |

Non repris volontairement : les **diamants** restent interdits
([#12](https://github.com/climech/grit/issues/12), invariant de conception),
les **notes/poids** ([#6](https://github.com/climech/grit/issues/6),
[#7](https://github.com/climech/grit/issues/7)) — l'interop avec le binaire Go
n'étant plus une contrainte, le schéma est passé en **v2** (`node_uid`,
`meta`) : `node_uid` stocke l'UID iCal de chaque tâche (upsert à
l'import, utilisé par `ical import` depuis la v2.5.0 ; l'export iCal reste
prévu).

## Compatibilité avec l'original

Le stockage est un **SQLite** dont les tables `nodes`/`links` sont celles du
grit Go (`~/.config/grit/graph.db`) : les bases v1 de l'upstream sont
**migrées automatiquement en v2** à l'ouverture (`node_uid`, `meta` en plus,
`PRAGMA user_version = 2`) — l'interop aller-retour avec le binaire Go a été
vérifiée en v1 dans les deux sens. La base étant un fichier unique,
`grit-rs backup` (API backup SQLite en ligne) ou `rclone`/`syncthing` sur le
fichier couvrent sauvegarde et synchro
([#25](https://github.com/climech/grit/issues/25)).

## Développement

```sh
cargo test                 # 76 tests (65 unitaires + 11 intégration CLI bout-en-bout)
cargo clippy --all-targets  # 0 warning
cargo fmt --check
```

```
src/
├── model.rs     — multitree en mémoire : nœuds, liens, validation (cycles/diamants), statuts, backprop
├── store.rs     — SQLite (schéma v2 : v1 upstream + node_uid/meta, migration auto), transactions, graphe par BFS, stats calendrier
├── app.rs       — logique métier : sélecteurs (id/date/alias), commandes, import
├── ical.rs      — import iCal RFC 5545 (VTODO/VEVENT -> tâches, upsert par UID)
├── text.rs      — rendu texte de l'arbre (├── └── ├··, [x]/[*]/[~]), tri naturel
├── graphviz.rs  — vue graphe façon fig2.png (layout ASCII) + export DOT
├── cli.rs       — sous-commandes clap
└── tui/         — TUI ratatui : arbre, graphe, calendrier (mois/agenda), navigation, éditions, dates, palette, aide
```

## Licence

[MIT](LICENSE) — comme l'upstream.
