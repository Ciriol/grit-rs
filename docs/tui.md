# TUI

With no argument, `grit-rs` opens the interactive TUI (ratatui): a **3-pane dashboard** — tree top-left (undated root nodes below a separator), agenda bottom-left, calendar on the right over the full height — with vim navigation, one-key check, cross-links, click on a calendar date to load that day's tree, and a fig2-style graph view (`w`).

## Key bindings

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
| `w` | **graph view** full screen of the sub-DAG (fig2 style): `j/k` node, `←/→/PgUp/PgDn` pan, **mouse click** selects a node, **drag** pans, `c` fold/unfold the selected subtree, `f` open-tasks-only filter, `L`/`u`/`m` arm a link/unlink/move (Enter or click on the target node applies it), `space` check, `Enter` view in the tree, `w`/Esc back |
| `Tab` / `c` | switch pane (tree → calendar → agenda); `c` = calendar pane directly |
| *mouse click* | click a calendar date = load that day's tree; click an agenda row = same; click in the tree = select the task |
| calendar pane | day cell = **remaining** (open) count of the day's **subtree**, and the cell (border + fill) is colored by the root of the day's tasks' parents — date root vs undated root, split diagonally when both (cross-link): `←/→/h/l` ±1 d, `↑/↓/j/k` ±7 d, `[`/`]` ±1 month, `t` today, `W` Mon/Sun week start (persisted), `Enter` loads the day, `a` adds under that day |
| agenda pane | `j/k`/arrows = selection, `Enter` loads the day or the undated root (window: 30 days from the displayed date); date rows in the `date_root` theme color, undated roots listed below a separator in the `undated_root` color |
| `d` / `D` | delete (recursively) with confirmation |
| `i` | import an indented-lines file |
| `t`, `T`, `,`/`.` | date list, today, previous/next day |
| `p` | cycle TUI theme (persisted in the `theme` meta key; `GRIT_THEME` env overrides at display; `grit-rs theme [name]` to list/set from the CLI) |
| `S` / `:settings` | **settings view**: theme, language (persisted in meta `lang`, applied live; `--lang`/`GRIT_LANG` still win), database file path, one-shot backup to `<db>.bak`, week start, hide completed, sort, bottom pane (agenda/stat) — all persisted in `meta` and reloaded at startup |
| `v` | view a node (id, date or alias) |
| `C` | hide/show checked tasks |
| `O` | sort: name → id → status |
| `s`, `/`, `:` | stat panel, filter, command palette |
| `?`, `Esc`, `q` | help, cancel, quit |

Rendering faithful to the original: `├── └── │  `, dotted `├··` for
multi-parent nodes, `[ ]`/`[~]`/`[x]`/`[*]` (`[*]` = completed on a day other
than the displayed date), natural sort of children.
