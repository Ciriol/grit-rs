# grit-rs

[![Rust](https://img.shields.io/badge/rust-1.99+-orange?logo=rust)](https://www.rust-lang.org/)

Réimplémentation en **Rust** de [grit](https://github.com/climech/grit)
(gestionnaire de tâches personnel basé sur les **multitrees**, écrit en Go par
climech), avec une **TUI interactive** (ratatui) en plus d'une CLI fidèle à
l'original.

Les tâches sont les nœuds d'un DAG (parent → enfant) ; un nœud peut avoir
plusieurs parents (liens croisés), mais pas de cycles ni de « diamants ». Les
**nœuds date** (`YYYY-MM-DD`) sont des racines auto-gérées qui planifient les
tâches dans le temps. Les statuts se propagent : cocher une tâche coche tout
son sous-arbre, et un parent devient `[x]` quand tous ses enfants le sont
(`[~]` sinon).

## Compatibilité avec l'original

Le stockage est un **SQLite de schéma identique** à celui du grit Go
(`~/.config/grit/graph.db`, `PRAGMA user_version = 1`, tables `nodes` /
`links`) : les deux outils peuvent lire et modifier **la même base**
(vérifié dans les deux sens avec le binaire Go compilé depuis
`climech/grit`).

## Installation

```sh
cargo install grit-rs        # depuis crates.io (binaires aussi dans les releases GitHub)
# ou depuis les sources :
cargo build --release        # le binaire est target/release/grit-rs
```

Les releases GitHub (`v*`) publient des archives précompilées
(`grit-rs-vX.Y.Z-<cible>.tar.gz` / `.zip` : linux x86_64/aarch64,
windows x86_64, macOS x86_64/arm64) via GitHub Actions, plus la publication
crates.io. `cargo install grit-rs` / `cargo binstall grit-rs` fonctionnent
donc directement.

Aucune dépendance système : SQLite est compilé depuis la source
(`rusqlite/bundled`).

## Utilisation

```sh
grit-rs                 # lance la TUI sur l'arbre du jour
grit-rs add [-p PRED | -r] [-a ALIAS] NOM...   # tâche sous PRED (défaut: aujourd'hui), racine, alias
grit-rs tree [-i] [-u] [-C] [--progress] [NŒUD]  # arbre (défaut: aujourd'hui)
grit-rs ls [NŒUD|all]   # enfants d'un nœud (défaut: racines hors dates) ; `all` = tous les nœuds (* = racine)
grit-rs find TEXTE      # recherche par nom (insensible à la casse)
grit-rs lsd             # nœuds date
grit-rs check NŒUD...   # cocher
grit-rs uncheck NŒUD... # décocher
grit-rs link ORIGINE CIBLES...
grit-rs unlink ORIGINE CIBLE
grit-rs move NŒUD ORIGINE CIBLE   # déplacer un nœud d'un parent à un autre (PR #32 upstream)
grit-rs rename NŒUD NOM...
grit-rs alias ID ALIAS / grit-rs unalias ID
grit-rs remove [-r] [-v] NŒUD...
grit-rs import [-p PRED | -r] [FICHIER]   # lignes indentées (défaut: stdin)
grit-rs export [-i] [NŒUD]          # exporte l'arbre en lignes indentées (inverse d'import, issue #36)
grit-rs graph [NŒUD]                # sous-DAG en graphe ASCII façon fig2.png (défaut: aujourd'hui)
grit-rs dot [NŒUD]                  # export Graphviz DOT (pipe vers `dot -Tpng -o fig.png`)
grit-rs stat NŒUD
grit-rs completions bash|zsh|fish|powershell|elvish   # autocomplétion shell (issue #8)
grit-rs backup [DEST]               # sauvegarde à chaud SQLite (défaut: <db>.bak, issue #25)
```

Options de `tree` (issues/PRs upstream #23, #31, #33 et PR #32) : `-i` tri par
id (ordre de création), `-u` non-faits d'abord, `-C` masque les nœuds cochés,
`--progress` affiche les cochés mais tronque leur sous-arbre.

Un nœud se désigne par son **id** (`(42)`), sa **date** (`2020-11-10`) ou son
**alias**.

Options globales : `--db CHEMIN` (ou env `GRIT_DB`) pour choisir la base
(défaut `$XDG_CONFIG_HOME/grit/graph.db` si la variable est posée, sinon
`~/.config/grit/graph.db` comme l'original — XDG est ainsi honoré même sur
macOS, issue #18).

La base étant un **fichier SQLite unique**, la sauvegarde/synchro est
triviale : `grit-rs backup` (API backup en ligne) ou `rclone`/`syncthing` sur
le fichier `graph.db` (issue #25). Un `--db` par projet permet des listes de
tâches par dossier versionnées avec git (issue #10).

### Raccourcis TUI

| Touche | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `g`/`G`, `Ctrl-d`/`Ctrl-u` | navigation |
| `h`/`←`, `l`/`→`, `Entrée` | plier / déplier |
| `espace` ou `x` | cocher / décocher (propagation auto) |
| `a` / `A` | ajouter un enfant / une racine |
| `r`, `e` | renommer, alias (vide = supprimer) |
| `L` puis `Entrée` sur la cible | créer un lien depuis la sélection |
| `u` puis `Entrée` sur la cible | supprimer un lien |
| `m` puis `Entrée` sur le nouveau parent | déplacer la sélection |
| `d` / `D` | supprimer (récursivement) avec confirmation |
| `i` | importer un fichier de lignes indentées |
| `t`, `T`, `,`/`.` | liste des dates, aujourd'hui, jour précédent/suivant |
| `v` | voir un nœud (id, date ou alias) |
| `C` | masquer/afficher les tâches cochées |
| `O` | changer le tri : nom → id → statut |
| `w` | **vue graphe** du sous-DAG sélectionné (style fig2.png : boîtes, flèches, liens croisés) ; `j/k` nœud, `←/→/PgUp/PgDn` pan, `espace` check, `Entrée` voir dans l'arbre, `w/Échap` retour |
| `s`, `/`, `:` | panneau stat, filtre, palette de commandes |
| `?`, `Échap`, `q` | aide, annuler, quitter |

Rendu fidèle à l'original : `├── └── │  `, pointillés `├··` pour les nœuds à
plusieurs parents, `[ ]`/`[~]`/`[x]`/`[*]` (`[*]` = fait un autre jour que la
date affichée), tri naturel des enfants.

## Développement

```sh
cargo test       # 37 tests unitaires (modèle, stockage, logique, TUI) + 5 tests CLI de bout en bout
cargo clippy --all-targets
```

Architecture :

```
src/
├── model.rs   — multitree en mémoire : nœuds, liens, validation (cycles/diamants), statuts, backprop
├── store.rs   — SQLite (schéma compatible upstream), transactions, graphe par BFS
├── app.rs     — logique métier : sélecteurs (id/date/alias), commandes, import
├── text.rs    — rendu texte de l'arbre (├── └── ├··, [x]/[*]/[~]), tri naturel
├── cli.rs     — sous-commandes clap fidèles au grit Go
└── tui/       — TUI ratatui : arbre, navigation, éditions, dates, palette, aide
```

## Licence

MIT (comme l'upstream).
