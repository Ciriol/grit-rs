# Commands

Full CLI reference of `grit-rs`.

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
| `dot [NODE]` | Graphviz DOT export → `grit-rs dot x \| dot -Tpng -o fig.png` ; `dot all` exporte **toute la base** (toutes racines + nœuds date), ouvrable dans [graph-tui](https://github.com/mixsoulgithub/graph-tui) : `grit-rs dot all > all.dot \|\| graph-tui all.dot` |
| `gtui [NODE]` | export JSON au format natif **`.gtui` v11** de [graph-tui](https://github.com/mixsoulgithub/graph-tui) (couleurs par statut, nœuds date en jaune) ; `gtui all` exporte **toute la base** → `grit-rs gtui all > all.gtui \|\| graph-tui all.gtui`. Les libellés longs sont automatiquement élargis (boîte jusqu'à 60 cols) puis wrappés sur plusieurs lignes (3 max) pour toujours tenir dans la boîte. `gtui all` organise les racines en **2 colonnes** : à gauche les racines sans date, à droite les nœuds date dans l'ordre chronologique en partant du bas vers le haut |
| `stat NODE` | node info (neighbors, status, progress, dates) |
| `completions bash\|zsh\|fish\|...` | shell completions |
| *global* | `--db PATH` / `GRIT_DB`, `--backend sqlite|flat|postgres|mysql` / `GRIT_BACKEND` (postgres/mysql : features cargo `postgres`/`mysql` du paquet, URL de connexion en `--db` ; ces backends optionnels nécessitent Rust ≥ 1.94 car sqlx 0.9 l'exige — le build par défaut reste MSRV 1.89), `--readonly` / `GRIT_READONLY`, `--lang` / `GRIT_LANG` — connexion : priorité CLI > env > `~/.config/grit/config.toml` ; `--readonly` lit la base sans la modifier (v1 non migrée) |
| `migrate --to-backend NAME --to-db PATH` | migrate the whole database to another backend (`sqlite`, `flat` = JSON file) |
| `doctor` | audit the whole database: multitree invariants (cycles, diamonds, dangling links) |
| `backup [DEST]` | hot SQLite backup (default `<db>.bak`) |

A node is selected by its **id** (`(42)`), its **date** (`2020-11-10`) or its
**alias**. Global options: `--db PATH` (or env `GRIT_DB`) for the database
(default `$XDG_CONFIG_HOME/grit/graph.db` if set, else
`~/.config/grit/graph.db` like the original — XDG honored even on macOS), and
`--lang en|fr|ja` (or env `GRIT_LANG`) for the UI language — default: `LC_ALL` /
`LC_MESSAGES` / `LANG`, else English. Messages are localized with Mozilla
Fluent (`locales/en.ftl`, `locales/fr.ftl`, `locales/ja.ftl`, embedded in the
binary; English is the fallback).
