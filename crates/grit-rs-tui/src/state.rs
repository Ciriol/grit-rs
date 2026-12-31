//! TUI state: visible rows, selection, modes and actions.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use grit_rs_core::date::{self, Date, Duration};
use ratatui::layout::Rect;

use crate::theme;
use grit_rs_core::app::{App, AppError, Resolved, SpanningTask, UndatedRootStat};
use grit_rs_core::model::{Graph, LinkRole, NodeId, Status, today};
use grit_rs_core::store::{DateParentKinds, DateStat};
use grit_rs_core::t;
use grit_rs_core::text::SortMode;

/// One agenda day row (issue #62): direct descendants stats when the day has
/// a date node, strict-intermediate interval tasks (X < day < Y), and the
/// due-day marker.
#[derive(Debug, Clone)]
pub struct AgendaDay {
    /// ISO day (YYYY-MM-DD).
    pub day: String,
    /// Direct descendants stats (None when the day has no date node).
    pub direct: Option<DateStat>,
    /// Open interval tasks spanning this day.
    pub spanning: Vec<SpanningTask>,
    /// This day is the due date of at least one interval task.
    pub is_due: bool,
}

/// One row of the agenda pane: a date, the "undated roots" separator, or an
/// undated root node.
#[derive(Debug, Clone)]
pub enum AgendaItem {
    /// ? (see source).
    Date(AgendaDay),
    /// Separator row.
    Separator,
    /// ? (see source).
    Root(UndatedRootStat),
}

#[derive(Debug, Clone)]
/// One visible tree row.
pub struct Row {
    /// ? (see source).
    pub id: NodeId,
    /// ? (see source).
    pub depth: usize,
    /// For each ancestor level: true if more siblings follow at that level.
    pub guides: Vec<bool>,
    /// ? (see source).
    pub is_last: bool,
    /// ? (see source).
    pub has_children: bool,
    /// ? (see source).
    pub multi_parent: bool,
    /// Role-tagged direct date parents (issue #62): (ISO date, role) pairs,
    /// e.g. [(declared X, Declared), (due Y, Due)] for an interval task.
    pub date_roles: Vec<(String, LinkRole)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// An armed link action.
pub enum Armed {
    /// ? (see source).
    Link(NodeId),
    /// ? (see source).
    Unlink(NodeId),
    /// Move `node` away from `origin` (None if root) onto the target row.
    Move {
        /// Node id rendered in this cell, if any.
        node: NodeId,
        /// Link origin.
        origin: Option<NodeId>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// What an input overlay does on submit.
pub enum InputAction {
    /// Add a child.
    AddChild,
    /// Add a root.
    AddRoot,
    /// Rename.
    Rename,
    /// Set alias.
    Alias,
    /// Import iCal from a file.
    ImportFile,
    /// View node command.
    ViewNode,
    /// Filter command.
    Filter,
    /// Set database path (persisted to config file, applied next launch).
    SetDbPath,
}

#[derive(Debug, Clone)]
/// State of a text input overlay.
pub struct InputState {
    /// ? (see source).
    pub prompt: String,
    /// ? (see source).
    pub buf: String,
    /// ? (see source).
    pub action: InputAction,
    /// Cursor position, in **chars** (0 = before the first char, `buf.chars().count()` = end).
    pub cursor: usize,
}

impl InputState {
    /// New input state with the cursor at the end of `buf`.
    pub fn new(prompt: String, buf: String, action: InputAction) -> Self {
        let cursor = buf.chars().count();
        Self {
            prompt,
            buf,
            action,
            cursor,
        }
    }

    /// Byte offset of the cursor inside `buf`.
    fn byte_pos(&self) -> usize {
        self.buf
            .char_indices()
            .nth(self.cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.buf.len())
    }

    /// Move the cursor one char to the left.
    pub fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    /// Move the cursor one char to the right.
    pub fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.buf.chars().count());
    }

    /// Move the cursor to the start of the buffer.
    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    /// Move the cursor to the end of the buffer.
    pub fn move_end(&mut self) {
        self.cursor = self.buf.chars().count();
    }

    /// Delete the char before the cursor (no-op at position 0).
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let end = self.byte_pos();
        let start = self.buf[..end]
            .char_indices()
            .last()
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.buf.replace_range(start..end, "");
        self.cursor -= 1;
    }

    /// Delete the char under the cursor (no-op at the end).
    pub fn delete(&mut self) {
        let start = self.byte_pos();
        if start >= self.buf.len() {
            return;
        }
        let len = self.buf[start..]
            .chars()
            .next()
            .map(|c| c.len_utf8())
            .unwrap_or(0);
        self.buf.replace_range(start..start + len, "");
    }

    /// Insert a char at the cursor position.
    pub fn insert(&mut self, c: char) {
        let pos = self.byte_pos();
        self.buf.insert(pos, c);
        self.cursor += 1;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Confirmed destructive action.
pub enum ConfirmAction {
    /// Delete command.
    Delete,
    /// Delete recursive command.
    DeleteRecursive,
}

#[derive(Debug, Clone)]
/// State of a confirmation overlay.
pub struct ConfirmState {
    /// ? (see source).
    pub prompt: String,
    /// ? (see source).
    pub action: ConfirmAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Palette command.
pub enum PalCmd {
    /// Add a child.
    AddChild,
    /// Add a root.
    AddRoot,
    /// Rename.
    Rename,
    /// Set alias.
    Alias,
    /// Check command.
    Check,
    /// Uncheck command.
    Uncheck,
    /// Link command.
    Link,
    /// Unlink command.
    Unlink,
    /// Move command.
    Move,
    /// Hide completed command.
    HideCompleted,
    /// Sort mode command.
    SortMode,
    /// Graph view command.
    GraphView,
    /// Delete command.
    Delete,
    /// Delete recursive command.
    DeleteRecursive,
    /// Import command.
    Import,
    /// View node command.
    ViewNode,
    /// Today command.
    Today,
    /// Date list command.
    Dates,
    /// Stat command.
    Stat,
    /// Filter command.
    Filter,
    /// Reload command.
    Reload,
    /// Calendar focus command.
    Calendar,
    /// Agenda focus command.
    AgendaFocus,
    /// Theme command.
    Theme,
    /// Settings command.
    Settings,
    /// Help command.
    Help,
    /// Quit command.
    Quit,
}

impl PalCmd {
    /// Localized palette label.
    pub fn label(&self) -> String {
        match self {
            PalCmd::AddChild => t!("pal-add-child"),
            PalCmd::AddRoot => t!("pal-add-root"),
            PalCmd::Rename => t!("pal-rename"),
            PalCmd::Alias => t!("pal-alias"),
            PalCmd::Check => t!("pal-check"),
            PalCmd::Uncheck => t!("pal-uncheck"),
            PalCmd::Link => t!("pal-link"),
            PalCmd::Unlink => t!("pal-unlink"),
            PalCmd::Move => t!("pal-move"),
            PalCmd::HideCompleted => t!("pal-hide-completed"),
            PalCmd::SortMode => t!("pal-sort-mode"),
            PalCmd::GraphView => t!("pal-graph-view"),
            PalCmd::Delete => t!("pal-delete"),
            PalCmd::DeleteRecursive => t!("pal-delete-recursive"),
            PalCmd::Import => t!("pal-import"),
            PalCmd::ViewNode => t!("pal-view-node"),
            PalCmd::Today => t!("pal-today"),
            PalCmd::Dates => t!("pal-dates"),
            PalCmd::Stat => t!("pal-stat"),
            PalCmd::Filter => t!("pal-filter"),
            PalCmd::Reload => t!("pal-reload"),
            PalCmd::Calendar => t!("pal-calendar"),
            PalCmd::AgendaFocus => t!("pal-agenda"),
            PalCmd::Theme => t!("pal-theme", "theme" => theme::current_name()),
            PalCmd::Settings => t!("pal-settings"),
            PalCmd::Help => t!("pal-help"),
            PalCmd::Quit => t!("pal-quit"),
        }
    }

    /// All palette commands.
    pub fn all() -> &'static [PalCmd] {
        &[
            PalCmd::AddChild,
            PalCmd::AddRoot,
            PalCmd::Rename,
            PalCmd::Alias,
            PalCmd::Check,
            PalCmd::Uncheck,
            PalCmd::Link,
            PalCmd::Unlink,
            PalCmd::Move,
            PalCmd::HideCompleted,
            PalCmd::SortMode,
            PalCmd::GraphView,
            PalCmd::Delete,
            PalCmd::DeleteRecursive,
            PalCmd::Import,
            PalCmd::ViewNode,
            PalCmd::Today,
            PalCmd::Dates,
            PalCmd::Stat,
            PalCmd::Filter,
            PalCmd::Reload,
            PalCmd::Calendar,
            PalCmd::AgendaFocus,
            PalCmd::Theme,
            PalCmd::Settings,
            PalCmd::Help,
            PalCmd::Quit,
        ]
    }
}

/// Which dashboard pane has the keyboard focus (default view: calendar on the
/// left, tree top-right, agenda bottom-right).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// Tree command.
    Tree,
    /// Calendar focus command.
    Calendar,
    /// Agenda pane.
    Agenda,
}

impl Focus {
    /// Node name.
    pub fn name(&self) -> String {
        match self {
            Focus::Tree => t!("focus-tree"),
            Focus::Calendar => t!("focus-calendar"),
            Focus::Agenda => t!("focus-agenda"),
        }
    }

    /// Next pane in cycle.
    pub fn next(&self) -> Focus {
        match self {
            Focus::Tree => Focus::Calendar,
            Focus::Calendar => Focus::Agenda,
            Focus::Agenda => Focus::Tree,
        }
    }
}

#[derive(Debug, Clone)]
/// Current interaction mode.
pub enum Mode {
    /// Dashboard (default).
    Normal,
    /// Layered digraph view (fig2-style) of `graph_root`'s sub-DAG.
    Graph {
        /// Selected graph box index.
        sel: usize,
        /// Graph horizontal scroll.
        scroll_x: u16,
        /// Graph vertical scroll.
        scroll_y: u16,
    },
    /// ? (see source).
    Input(InputState),
    /// ? (see source).
    Confirm(ConfirmState),
    /// Help command.
    Help,
    /// ? (see source).
    Dates {
        /// Selectable items.
        items: Vec<String>,
        /// Selected row index.
        selected: usize,
    },
    /// ? (see source).
    Palette {
        /// Palette query.
        query: String,
        /// Selected row index.
        selected: usize,
    },
    /// Settings overlay (key `S` / `:settings`): list of rows, `sel` is the
    /// selected row index.
    Settings {
        /// Selected graph box index.
        sel: usize,
    },
}

/// The three top-level mods shown as tabs in the header. `Graph` and `Settings`
/// are overlay mods on top of the dashboard (`Normal`); transient overlays
/// (Help, Palette, …) keep the underlying mod highlighted via `last_mod`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mod {
    /// Dashboard mod.
    Dashboard,
    /// Graph mod state.
    Graph,
    /// Settings command.
    Settings,
}

impl Mod {
    /// Node name.
    pub fn name(&self) -> String {
        match self {
            Mod::Dashboard => t!("tui-mod-dashboard"),
            Mod::Graph => t!("tui-mod-graph"),
            Mod::Settings => t!("tui-mod-settings"),
        }
    }

    /// Next pane in cycle.
    pub fn next(&self) -> Mod {
        match self {
            Mod::Dashboard => Mod::Graph,
            Mod::Graph => Mod::Settings,
            Mod::Settings => Mod::Dashboard,
        }
    }
}

/// One row of the settings view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKind {
    /// Theme command.
    Theme,
    /// Language row.
    Lang,
    /// Database path row (editable: persisted to the config file).
    DbPath,
    /// Storage backend row.
    Backend,
    /// Read-only row.
    Readonly,
    /// Backup command.
    Backup,
    /// Week start row.
    WeekStart,
    /// Hide completed command.
    HideCompleted,
    /// Sort mode command.
    SortMode,
    /// Bottom pane row.
    BottomPane,
    /// Public holidays row (calendar icons/colors toggle).
    Holidays,
    /// Holidays country row (cycles FR → UK → US).
    HolidayCountry,
}

/// A rendered settings row: localized label, current value, action.
#[derive(Debug, Clone)]
pub struct SettingRow {
    /// ? (see source).
    pub kind: SettingKind,
    /// ? (see source).
    pub label: String,
    /// ? (see source).
    pub value: String,
}

#[derive(Debug, Clone)]
/// Transient status message.
pub struct Message {
    /// ? (see source).
    pub text: String,
    /// ? (see source).
    pub error: bool,
}

/// Whole TUI state.
pub struct Tui {
    /// ? (see source).
    pub app: App,
    /// ? (see source).
    pub view: String,
    /// ? (see source).
    pub view_id: NodeId,
    /// ? (see source).
    pub graph: Graph,
    /// ? (see source).
    pub rows: Vec<Row>,
    /// ? (see source).
    pub selected: usize,
    /// ? (see source).
    pub scroll: usize,
    /// ? (see source).
    pub collapsed: HashSet<NodeId>,
    /// ? (see source).
    pub filter: Option<String>,
    /// ? (see source).
    pub mode: Mode,
    /// Last mod entered (Graph/Settings); lets transient overlays keep the
    /// right tab highlighted in the header.
    pub last_mod: Mod,
    /// ? (see source).
    pub message: Option<Message>,
    /// ? (see source).
    pub show_stat: bool,
    /// ? (see source).
    pub armed: Option<Armed>,
    /// ? (see source).
    pub sort_mode: SortMode,
    /// ? (see source).
    pub hide_completed: bool,
    /// Affiche les jours fériés légaux français dans le calendrier (icône +
    /// couleur) ; persisté dans le meta `show_holidays`, actif par défaut.
    pub show_holidays: bool,
    /// Pays dont on affiche les fêtes dans le calendrier (indépendant de la
    /// langue) ; persisté dans le meta `holiday_country`, défaut France.
    pub holiday_country: grit_rs_core::holidays::Country,
    /// ? (see source).
    pub graph_layout: Option<grit_rs_core::graphviz::Layout>,
    /// ? (see source).
    pub graph_root: NodeId,
    // dashboard state
    /// ? (see source).
    pub focus: Focus,
    /// ? (see source).
    pub cal_cursor: Date,
    /// ? (see source).
    pub week_monday: bool,
    /// ? (see source).
    pub agenda_sel: usize,
    /// Calendar cell rects (rendered) for mouse hit-testing: (rect, date).
    pub cal_cells: Vec<(Rect, Date)>,
    /// Tree pane area (rendered) for mouse hit-testing.
    pub tree_area: Rect,
    /// Agenda row rects (rendered): (rect, row index).
    pub agenda_cells: Vec<(Rect, usize)>,
    /// Root nodes without a date, merged into the tree pane when the view is
    /// a date node; `undated_marker` is the row index of the separator.
    pub undated_roots: Vec<NodeId>,
    /// ? (see source).
    pub undated_marker: Option<usize>,
    /// Explicit language override (`--lang` / `GRIT_LANG`); wins over meta
    /// `lang` when set.
    pub lang_explicit: Option<String>,
    // graph view state
    /// Collapsed subtrees in the graph view (children not rendered).
    pub graph_collapsed: HashSet<NodeId>,
    /// Graph view filter: only open (uncompleted) tasks are rendered.
    pub graph_filter_open: bool,
    /// Graph view scope: show the whole database (all roots) instead of just
    /// `graph_root`'s sub-DAG.
    pub graph_show_all: bool,
    /// Graph view label style: show only node IDs `(id)` instead of full names.
    pub graph_ids_only: bool,
    /// Graph pane inner area (rendered) for mouse hit-testing.
    pub graph_area: Rect,
}

impl Tui {
    /// Create the TUI state for a view.
    pub fn new(app: App, view: String) -> Self {
        let cal_cursor = Self::parse_view_date(&view);
        let week_monday = app.meta_get("week_start").ok().flatten().as_deref() != Some("sunday");
        let hide_completed = app.meta_get("hide_completed").ok().flatten().as_deref() == Some("1");
        let show_stat = app.meta_get("show_stat").ok().flatten().as_deref() == Some("1");
        // Fêtes légales : actives par défaut, désactivables via meta "0".
        let show_holidays = app.meta_get("show_holidays").ok().flatten().as_deref() != Some("0");
        // Pays des fêtes : indépendant de la langue, défaut France.
        let holiday_country = app
            .meta_get("holiday_country")
            .ok()
            .flatten()
            .map(|s| grit_rs_core::holidays::Country::from_meta(&s))
            .unwrap_or(grit_rs_core::holidays::Country::France);
        let sort_mode = match app.meta_get("sort_mode").ok().flatten().as_deref() {
            Some("id") => SortMode::Id,
            Some("status") => SortMode::Status,
            _ => SortMode::Name,
        };
        // Thème TUI : env GRIT_THEME > meta `theme` > défaut (voir theme::resolve)
        theme::init(
            std::env::var("GRIT_THEME").ok().as_deref(),
            app.meta_get("theme").ok().flatten().as_deref(),
        );
        let mut tui = Tui {
            app,
            view,
            view_id: 0,
            graph: Graph::new(),
            rows: Vec::new(),
            selected: 0,
            scroll: 0,
            collapsed: HashSet::new(),
            filter: None,
            mode: Mode::Normal,
            last_mod: Mod::Dashboard,
            message: None,
            show_stat,
            show_holidays,
            holiday_country,
            armed: None,
            sort_mode,
            hide_completed,
            graph_layout: None,
            graph_root: 0,
            focus: Focus::Tree,
            cal_cursor,
            week_monday,
            agenda_sel: 0,
            cal_cells: Vec::new(),
            tree_area: Rect::default(),
            agenda_cells: Vec::new(),
            undated_roots: Vec::new(),
            undated_marker: None,
            lang_explicit: None,
            graph_collapsed: HashSet::new(),
            graph_filter_open: false,
            graph_show_all: false,
            graph_ids_only: false,
            graph_area: Rect::default(),
        };
        tui.reload();
        tui
    }

    /// Set an informational message.
    pub fn info(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            error: false,
        });
    }

    /// Whether it is an error.
    pub fn error(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            error: true,
        });
    }

    fn err_text(e: &AppError) -> String {
        e.to_string()
    }

    /// Reloads the graph for the current view and rebuilds visible rows.
    pub fn reload(&mut self) {
        match self.app.get_graph(&self.view) {
            Ok(Some(g)) => {
                self.view_id = match self.app.resolve(&self.view) {
                    Ok(Resolved::Id(id)) => id,
                    _ => 0,
                };
                self.graph = g;
            }
            Ok(None) => {
                // view root vanished (deleted) -> fall back to today
                self.view = today();
                self.view_id = match self.app.resolve(&self.view) {
                    Ok(Resolved::Id(id)) => id,
                    _ => 0,
                };
                self.graph = self
                    .app
                    .get_graph(&self.view)
                    .ok()
                    .flatten()
                    .unwrap_or_default();
            }
            Err(e) => {
                self.error(Self::err_text(&e));
                self.graph = Graph::new();
            }
        }
        // When viewing a date node, the tree pane also shows the undated root
        // nodes (below a separator), like `ls` does in the CLI.
        self.undated_roots.clear();
        self.undated_marker = None;
        let view_is_date = self
            .graph
            .get(self.view_id)
            .map(|n| n.is_date_node())
            .unwrap_or(false);
        if view_is_date {
            // Use the store root id of each undated root: `get_graph` is a
            // bidirectional BFS, so a cross-linked component may contain
            // several parentless nodes and picking one via HashMap iteration
            // made the undated-roots list random (and duplicated) per reload.
            for (rid, g) in self.app.roots_with_ids().unwrap_or_default() {
                self.undated_roots.push(rid);
                for (id, n) in g.nodes() {
                    if !self.graph.nodes().contains_key(id) {
                        self.graph.add_node(n.clone());
                    }
                }
            }
        }
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    /// Recompute the visible tree rows.
    pub fn rebuild_rows(&mut self) {
        let mut rows = Vec::new();
        // issue #62 : rôle-tagged date parents per node (extended ⇄ badge).
        let date_roles = self.app.date_roles_map().unwrap_or_default();
        let filter = self.filter.clone();
        // When filtering, show matching nodes plus their ancestors.
        let visible: Option<HashSet<NodeId>> = filter.as_ref().map(|f| {
            let f = f.to_lowercase();
            let mut set: HashSet<NodeId> = self
                .graph
                .nodes()
                .iter()
                .filter(|(_, n)| n.name.to_lowercase().contains(&f))
                .map(|(id, _)| *id)
                .collect();
            for id in set.clone() {
                set.extend(self.graph.ancestor_ids(id));
            }
            set
        });

        struct WalkCtx<'a> {
            g: &'a Graph,
            rows: &'a mut Vec<Row>,
            collapsed: &'a HashSet<NodeId>,
            visible: &'a Option<HashSet<NodeId>>,
            hide_completed: bool,
            roles: &'a HashMap<NodeId, Vec<(String, LinkRole)>>,
        }

        fn walk(c: &mut WalkCtx, id: NodeId, depth: usize, guides: &mut Vec<bool>) {
            let g = c.g;
            let Some(n) = g.get(id) else { return };
            if let Some(v) = c.visible
                && !v.contains(&id)
            {
                return;
            }
            if c.hide_completed && depth > 0 && g.status(id) == Status::Completed {
                return;
            }
            let is_last = guides.last().copied().unwrap_or(true);
            c.rows.push(Row {
                id,
                depth,
                guides: guides.clone(),
                is_last,
                has_children: !n.children.is_empty(),
                multi_parent: n.parents.len() > 1,
                date_roles: c.roles.get(&id).cloned().unwrap_or_default(),
            });
            if !n.children.is_empty() && (c.visible.is_some() || !c.collapsed.contains(&id)) {
                for (i, &ch) in n.children.iter().enumerate() {
                    guides.push(i < n.children.len() - 1);
                    walk(c, ch, depth + 1, guides);
                    guides.pop();
                }
            }
        }

        let mut guides = Vec::new();
        if self.graph.get(self.view_id).is_some() {
            let mut ctx = WalkCtx {
                g: &self.graph,
                rows: &mut rows,
                collapsed: &self.collapsed,
                visible: &visible,
                hide_completed: self.hide_completed,
                roles: &date_roles,
            };
            walk(&mut ctx, self.view_id, 0, &mut guides);
        }
        if rows.is_empty() {
            // mock/empty view: single row for the view root
            if let Some(n) = self.graph.get(self.view_id) {
                rows.push(Row {
                    id: n.id,
                    depth: 0,
                    guides: vec![],
                    is_last: true,
                    has_children: false,
                    multi_parent: false,
                    date_roles: Vec::new(),
                });
            }
        }
        let undated = self.undated_roots.clone();
        if visible.is_none() && !undated.is_empty() {
            // separator row (id -1, not a real node), then each undated root
            rows.push(Row {
                id: -1,
                depth: 0,
                guides: vec![],
                is_last: true,
                has_children: false,
                multi_parent: false,
                date_roles: Vec::new(),
            });
            self.undated_marker = Some(rows.len() - 1);
            for rid in undated {
                if self.graph.get(rid).is_some() {
                    let mut ctx = WalkCtx {
                        g: &self.graph,
                        rows: &mut rows,
                        collapsed: &self.collapsed,
                        visible: &visible,
                        hide_completed: self.hide_completed,
                        roles: &date_roles,
                    };
                    walk(&mut ctx, rid, 0, &mut Vec::new());
                }
            }
        } else {
            self.undated_marker = None;
        }
        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        if self.rows.is_empty() {
            self.selected = 0;
        }
    }

    /// Id of the selected row.
    pub fn selected_id(&self) -> Option<NodeId> {
        // id -1 is the "undated roots" separator row, not a real node
        // (id 0 stays valid: mock date node of an empty view)
        self.rows
            .get(self.selected)
            .filter(|r| r.id >= 0)
            .map(|r| r.id)
    }

    /// Move the selection by `d` rows.
    pub fn move_sel(&mut self, delta: isize) {
        let len = self.rows.len();
        if len == 0 {
            return;
        }
        let cur = self.selected as isize;
        let next = (cur + delta).clamp(0, len as isize - 1) as usize;
        self.selected = next;
    }

    /// Switch the view to a node/date selector.
    pub fn set_view(&mut self, sel: &str) {
        match self.app.get_graph(sel) {
            Ok(Some(_)) => {
                self.view = sel.to_string();
                self.cal_cursor = Self::parse_view_date(&self.view);
                self.collapsed.clear();
                self.reload();
                self.info(t!("tui-view", "sel" => sel));
            }
            Ok(None) => self.error(t!("err-node-not-found")),
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    // ----- actions -----

    /// Check/uncheck the selected node.
    pub fn toggle_check(&mut self) {
        let Some(id) = self.selected_id() else { return };
        if id == 0 {
            // mock date row of an empty view: nothing to check
            self.info(t!("tui-select-task-not-date"));
            return;
        }
        let status = self.graph.status(id);
        let sel = id.to_string();
        let r = if status == Status::Completed {
            self.app.uncheck(&sel)
        } else {
            self.app.check(&sel)
        };
        match r {
            Ok(()) => {
                self.info(if status == Status::Completed {
                    t!("tui-unchecked", "id" => id)
                } else {
                    t!("tui-checked", "id" => id)
                });
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Fold/unfold the selected node.
    pub fn toggle_expand(&mut self) {
        let Some(row) = self.rows.get(self.selected).cloned() else {
            return;
        };
        if !row.has_children {
            return;
        }
        if self.collapsed.remove(&row.id) {
            self.info(t!("tui-collapsed", "id" => row.id));
        } else {
            self.collapsed.insert(row.id);
            self.info(t!("tui-expanded", "id" => row.id));
        }
        self.rebuild_rows();
    }

    /// Collapse the selected node.
    pub fn collapse(&mut self) {
        let Some(row) = self.rows.get(self.selected).cloned() else {
            return;
        };
        if row.has_children && !self.collapsed.contains(&row.id) {
            self.collapsed.insert(row.id);
            self.rebuild_rows();
        } else if row.depth > 0 {
            // move to parent row
            for (i, r) in self.rows.iter().enumerate() {
                if i < self.selected && r.depth == row.depth - 1 {
                    self.selected = i;
                    break;
                }
            }
        }
    }

    /// Submit the current input.
    pub fn do_input(&mut self, state: &InputState) {
        let text = state.buf.trim().to_string();
        if state.action == InputAction::Filter {
            self.filter = if text.is_empty() { None } else { Some(text) };
            self.rebuild_rows();
            self.mode = Mode::Normal;
            if self.filter.is_some() {
                self.info(
                    t!("tui-filter", "f" => self.filter.as_deref().expect("checked is_some above")),
                );
            }
            return;
        }
        if text.is_empty() {
            self.mode = Mode::Normal;
            return;
        }
        match state.action {
            InputAction::AddChild => {
                // a mock date row has id 0: use the view selector string instead
                let parent = match self.selected_id() {
                    Some(id) if id > 0 => id.to_string(),
                    _ => self.view.clone(),
                };
                match self.app.add_child(&text, &parent) {
                    Ok((id, _pid)) => {
                        self.info(t!("tui-added", "id" => id, "name" => text));
                        self.collapsed.remove(&self.view_id);
                        if let Some(p) = self.selected_id() {
                            self.collapsed.remove(&p);
                        }
                        self.reload();
                        self.select_id(id);
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
            }
            InputAction::AddRoot => match self.app.add_root(&text) {
                Ok(id) => {
                    self.info(t!("tui-added-root", "id" => id, "name" => text));
                    self.reload();
                    self.select_id(id);
                }
                Err(e) => self.error(Self::err_text(&e)),
            },
            InputAction::Rename => {
                let Some(id) = self.selected_id() else { return };
                match self.app.rename(&id.to_string(), &text) {
                    Ok(()) => {
                        self.info(t!("tui-renamed", "id" => id, "name" => text));
                        self.reload();
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
            }
            InputAction::Alias => {
                let Some(id) = self.selected_id() else { return };
                let alias = if text.is_empty() {
                    None
                } else {
                    Some(text.as_str())
                };
                match self.app.set_alias(id, alias) {
                    Ok(()) => {
                        self.info(t!("tui-alias-set", "id" => id));
                        self.reload();
                    }
                    Err(e) => self.error(Self::err_text(&e)),
                }
            }
            InputAction::ImportFile => {
                let path = Path::new(&text);
                let r = std::fs::File::open(path)
                    .map_err(|e| e.to_string())
                    .and_then(|f| {
                        let trees = App::import_trees(std::io::BufReader::new(f))
                            .map_err(|e| e.to_string())?;
                        let mut ids = Vec::new();
                        for t in &trees {
                            ids.push(
                                self.app
                                    .add_child_tree(t, &self.view)
                                    .map_err(|e| e.to_string())?,
                            );
                        }
                        Ok(ids)
                    });
                match r {
                    Ok(ids) => {
                        self.info(t!("tui-imported", "count" => ids.len()));
                        self.reload();
                    }
                    Err(e) => self.error(e),
                }
            }
            InputAction::ViewNode => self.set_view(&text),
            InputAction::SetDbPath => {
                let mut cfg = grit_rs_core::config::Config::load();
                if let Err(e) = cfg.set_and_save("db", &text) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "db", "value" => text.as_str()));
                }
            }
            InputAction::Filter => {
                self.filter = Some(text.clone());
                self.rebuild_rows();
                self.info(t!("tui-filter", "f" => text));
            }
        }
        self.mode = Mode::Normal;
    }

    /// Select a row by node id.
    pub fn select_id(&mut self, id: NodeId) {
        if let Some(pos) = self.rows.iter().position(|r| r.id == id) {
            self.selected = pos;
        }
    }

    /// Run the confirmed action.
    pub fn do_confirm(&mut self, action: ConfirmAction) {
        let Some(id) = self.selected_id() else { return };
        let sel = id.to_string();
        let r = match action {
            ConfirmAction::Delete => self.app.remove_node(&sel).map(|o| o.len()),
            ConfirmAction::DeleteRecursive => self.app.remove_node_recursive(&sel).map(|d| d.len()),
        };
        match r {
            Ok(n) => {
                self.info(t!("tui-removed", "count" => n, "id" => id));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Arm a link/unlink/move action.
    pub fn arm(&mut self, armed: Armed) {
        self.armed = Some(armed);
        let msg = match armed {
            Armed::Link(id) => t!("tui-armed-link", "id" => id),
            Armed::Unlink(id) => t!("tui-armed-unlink", "id" => id),
            Armed::Move { node, origin } => t!(
                "tui-armed-move",
                "node" => node,
                "origin" => origin
                    .map(|o| format!("({o})"))
                    .unwrap_or_else(|| t!("tui-origin-root"))
            ),
        };
        self.info(msg);
    }

    /// Apply the armed action to the selection.
    pub fn perform_armed(&mut self) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let Some(target) = self.selected_id() else {
            return;
        };
        // a mock date row has id 0: use the view selector string instead
        let target_sel = if target == 0 {
            self.view.clone()
        } else {
            target.to_string()
        };
        let r = match armed {
            Armed::Link(origin) => self.app.link(&origin.to_string(), &target_sel),
            Armed::Unlink(origin) => self.app.unlink(&origin.to_string(), &target_sel),
            Armed::Move { node, origin } => match origin {
                Some(o) => self
                    .app
                    .move_node(&node.to_string(), &o.to_string(), &target_sel),
                None => self.app.link(&target_sel, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => target));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Performs the armed action with a calendar date as the target. The
    /// direction is the only valid one towards a date: the armed node becomes
    /// a *child* of the date node (`link(date, node)` — linking `node -> date`
    /// is always rejected with CannotUnrootDateNode). The date node is
    /// created if it does not exist yet (mock date).
    pub fn perform_armed_on_date(&mut self, date: &str) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let r = match armed {
            Armed::Link(node) => self.app.link(date, &node.to_string()),
            Armed::Unlink(node) => self.app.unlink(date, &node.to_string()),
            Armed::Move { node, origin } => match origin {
                Some(o) => self.app.move_node(&node.to_string(), &o.to_string(), date),
                None => self.app.link(date, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => date));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Performs the armed action with a node target selector, using the tree
    /// direction (the armed node is the parent: `link(armed, target)`).
    pub fn perform_armed_on_target(&mut self, target_sel: &str) {
        let Some(armed) = self.armed.take() else {
            return;
        };
        let r = match armed {
            Armed::Link(origin) => self.app.link(&origin.to_string(), target_sel),
            Armed::Unlink(origin) => self.app.unlink(&origin.to_string(), target_sel),
            Armed::Move { node, origin } => match origin {
                Some(o) => self
                    .app
                    .move_node(&node.to_string(), &o.to_string(), target_sel),
                None => self.app.link(target_sel, &node.to_string()),
            },
        };
        match r {
            Ok(()) => {
                self.info(t!("tui-done", "armed" => format!("{armed:?}"), "target" => target_sel));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Computes the graph layout according to the current view options
    /// (`graph_show_all`, `graph_ids_only`, `graph_filter_open`, collapsed).
    fn compute_graph_layout(&self) -> grit_rs_core::graphviz::Layout {
        use grit_rs_core::graphviz::{LabelStyle, layout_full_styled, layout_styled};
        let g = self.graph_view_graph();
        let style = if self.graph_ids_only {
            LabelStyle::IdsOnly
        } else {
            LabelStyle::Full
        };
        if self.graph_show_all {
            layout_full_styled(&g, grit_rs_core::graphviz::MAX_LABEL, style)
        } else {
            layout_styled(
                &g,
                self.graph_root,
                grit_rs_core::graphviz::MAX_LABEL,
                style,
            )
        }
    }

    /// Enters the graph view for the currently selected node (or the view root).
    pub fn enter_graph(&mut self) {
        let root = self.selected_id().unwrap_or(self.view_id);
        if !self.graph_show_all && self.graph.get(root).is_none() {
            self.error(t!("err-node-not-found"));
            return;
        }
        self.graph_root = root;
        self.graph_layout = Some(self.compute_graph_layout());
        self.last_mod = Mod::Graph;
        self.mode = Mode::Graph {
            sel: 0,
            scroll_x: 0,
            scroll_y: 0,
        };
        if self.graph_show_all {
            self.info(t!("tui-graph-view-info-all"));
        } else {
            self.info(t!("tui-graph-view-info", "root" => root));
        }
    }

    /// The mod currently shown as active in the header tabs.
    pub fn active_mod(&self) -> Mod {
        match &self.mode {
            Mode::Graph { .. } => Mod::Graph,
            Mode::Settings { .. } => Mod::Settings,
            Mode::Normal => Mod::Dashboard,
            // transient overlay on top of a mod: keep that mod highlighted
            _ => self.last_mod,
        }
    }

    /// Tab: cycle Dashboard -> Graph -> Settings -> Dashboard.
    pub fn cycle_mod(&mut self) {
        match self.active_mod() {
            Mod::Dashboard => self.enter_graph(),
            Mod::Graph => {
                self.last_mod = Mod::Settings;
                self.mode = Mode::Settings { sel: 0 };
            }
            Mod::Settings => self.mode = Mode::Normal,
        }
    }

    /// Node id selected in the graph mod.
    pub fn graph_selected_id(&self) -> Option<NodeId> {
        match &self.mode {
            Mode::Graph { sel, .. } => self
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(*sel).map(|b| b.id)),
            _ => None,
        }
    }

    /// Rebuilds the graph layout after a mutation.
    pub fn refresh_graph(&mut self) {
        if self.graph_layout.is_some() {
            self.graph_layout = Some(self.compute_graph_layout());
        }
    }

    /// Cycle name -> id -> status.
    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = match self.sort_mode {
            SortMode::Name => SortMode::Id,
            SortMode::Id => SortMode::Status,
            SortMode::Status => SortMode::Name,
            // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
            _ => SortMode::Name,
        };
        self.info(t!("tui-sort-info", "mode" => format!("{:?}", self.sort_mode)));
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    /// Toggle hiding completed tasks.
    pub fn toggle_hide_completed(&mut self) {
        self.hide_completed = !self.hide_completed;
        self.info(if self.hide_completed {
            t!("tui-checked-hidden")
        } else {
            t!("tui-checked-shown")
        });
        self.rebuild_rows();
    }

    /// All date nodes, for the date list overlay.
    pub fn date_list(&self) -> Vec<String> {
        let mut dates: Vec<String> = self.app.date_node_names().unwrap_or_default();
        dates.sort();
        dates.reverse(); // most recent first
        let t = today();
        if !dates.contains(&t) {
            dates.insert(0, t);
        }
        dates
    }

    /// Steps the view to the previous/next date node. `forward` = newer date.
    /// The date list is sorted most-recent-first.
    pub fn step_date(&mut self, forward: bool) {
        let dates = self.date_list();
        if dates.is_empty() {
            return;
        }
        let cur = self.view.clone();
        let pos = dates.iter().position(|d| *d == cur);
        let next = match pos {
            Some(i) => {
                if forward {
                    i.checked_sub(1).and_then(|j| dates.get(j).cloned())
                } else {
                    dates.get(i + 1).cloned()
                }
            }
            None => {
                if forward {
                    dates.first().cloned()
                } else {
                    dates.last().cloned()
                }
            }
        };
        if let Some(d) = next
            && d != cur
        {
            self.set_view(&d);
        }
    }

    // ----- dashboard: calendar pane + agenda pane -----

    /// Parse a view selector as a date.
    pub fn parse_view_date(view: &str) -> Date {
        date::parse_date(view)
            .unwrap_or_else(|| date::parse_date(&today()).expect("today() is a valid date"))
    }

    /// Cycle the focused pane.
    pub fn focus_next(&mut self) {
        self.focus = self.focus.next();
    }

    /// First cell of the month grid: the week-start day on or before the
    /// 1st of the cursor's month.
    pub fn month_anchor(cursor: Date, week_monday: bool) -> Date {
        let first = date::ymd_i32(cursor.year(), cursor.month() as u32, 1)
            .expect("day 1 exists in every month");
        let wd = first.weekday().number_days_from_monday() as i64; // Mon=0 .. Sun=6
        let offset = if week_monday { wd } else { (wd + 1) % 7 };
        first - Duration::days(offset)
    }

    /// First day of the cursor's week (monday or sunday according to
    /// week_start) — used by the « 1 week » strip (issue #60 variante N1).
    pub fn week_anchor(cursor: Date, week_monday: bool) -> Date {
        let wd = cursor.weekday().number_days_from_monday() as i64; // Mon=0 .. Sun=6
        let offset = if week_monday { wd } else { (wd + 1) % 7 };
        cursor - Duration::days(offset)
    }

    /// Move the calendar cursor by `d` days.
    pub fn cal_move_days(&mut self, days: i64) {
        self.cal_cursor += Duration::days(days);
        self.cal_agenda_snap();
    }

    /// Move the calendar cursor by `m` months.
    pub fn cal_step_month(&mut self, delta: i32) {
        self.cal_cursor = add_months_clamped(self.cal_cursor, delta);
        self.cal_agenda_snap();
    }

    /// Reset the cursor to today.
    pub fn cal_today(&mut self) {
        self.cal_cursor = Self::parse_view_date(&today());
        self.cal_agenda_snap();
    }

    /// Toggle Monday/Sunday week start.
    pub fn cal_toggle_week_start(&mut self) {
        self.week_monday = !self.week_monday;
        let v = if self.week_monday { "monday" } else { "sunday" };
        if let Err(e) = self.app.meta_set("week_start", v) {
            self.error(e.to_string());
        }
    }

    /// Passe au thème suivant du registre, applique immédiatement et persiste
    /// dans la meta `theme` (sauf si l'env GRIT_THEME override l'affichage).
    pub fn theme_cycle(&mut self) {
        let names: Vec<&'static str> = theme::theme_names().collect();
        let cur = theme::current_name();
        let next = names
            .iter()
            .position(|n| *n == cur)
            .map(|i| names[(i + 1) % names.len()])
            .unwrap_or(theme::DEFAULT_THEME);
        theme::set_current(next);
        if let Err(e) = self.app.meta_set("theme", next) {
            self.error(e.to_string());
        }
        self.info(t!("tui-theme-changed", "theme" => next));
    }

    /// Rows of the settings view (labels/values localized at build time).
    pub fn settings_rows(&self) -> Vec<SettingRow> {
        let db = self.app.db_path().display().to_string();
        let mut bak = self.app.db_path().as_os_str().to_os_string();
        bak.push(".bak");
        let backup_dest = PathBuf::from(bak).display().to_string();
        vec![
            SettingRow {
                kind: SettingKind::Theme,
                label: t!("tui-set-theme"),
                value: theme::current_name().to_string(),
            },
            SettingRow {
                kind: SettingKind::Lang,
                label: t!("tui-set-lang"),
                value: grit_rs_core::i18n::current_locale(),
            },
            SettingRow {
                kind: SettingKind::DbPath,
                label: t!("tui-set-db"),
                value: db,
            },
            SettingRow {
                kind: SettingKind::Backend,
                label: t!("tui-set-backend"),
                value: self.app.store.backend().to_string(),
            },
            SettingRow {
                kind: SettingKind::Readonly,
                label: t!("tui-set-readonly"),
                value: if self.app.store.is_readonly() {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::Backup,
                label: t!("tui-set-backup"),
                value: backup_dest,
            },
            SettingRow {
                kind: SettingKind::WeekStart,
                label: t!("tui-set-weekstart"),
                value: if self.week_monday {
                    t!("tui-val-monday")
                } else {
                    t!("tui-val-sunday")
                },
            },
            SettingRow {
                kind: SettingKind::HideCompleted,
                label: t!("tui-set-hide"),
                value: if self.hide_completed {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::SortMode,
                label: t!("tui-set-sort"),
                value: match self.sort_mode {
                    SortMode::Name => t!("tui-val-sort-name"),
                    SortMode::Id => t!("tui-val-sort-id"),
                    SortMode::Status => t!("tui-val-sort-status"),
                    // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
                    _ => t!("tui-val-sort-name"),
                },
            },
            SettingRow {
                kind: SettingKind::BottomPane,
                label: t!("tui-set-pane"),
                value: if self.show_stat {
                    t!("tui-val-stat")
                } else {
                    t!("tui-val-agenda")
                },
            },
            SettingRow {
                kind: SettingKind::Holidays,
                label: t!("tui-set-holidays"),
                value: if self.show_holidays {
                    t!("tui-val-on")
                } else {
                    t!("tui-val-off")
                },
            },
            SettingRow {
                kind: SettingKind::HolidayCountry,
                label: t!("tui-set-holiday-country"),
                value: grit_rs_core::i18n::t(self.holiday_country.name_key()),
            },
        ]
    }

    /// Activates (cycles / toggles / runs) the settings row `kind` and
    /// persists the new value in the `meta` table.
    pub fn activate_setting(&mut self, kind: SettingKind) {
        match kind {
            SettingKind::Theme => self.theme_cycle(),
            SettingKind::Lang => {
                let langs = grit_rs_core::i18n::AVAILABLE;
                let cur = grit_rs_core::i18n::current_locale();
                let next = langs
                    .iter()
                    .position(|l| *l == cur)
                    .map(|i| langs[(i + 1) % langs.len()])
                    .unwrap_or(langs[0]);
                if let Err(e) = self.app.meta_set("lang", next) {
                    self.error(e.to_string());
                    return;
                }
                // priorité : --lang/GRIT_LANG explicite > meta `lang`
                let effective = self.lang_explicit.as_deref().unwrap_or(next);
                grit_rs_core::i18n::init(Some(effective));
                self.info(t!("tui-lang-changed", "lang" => next));
            }
            SettingKind::DbPath => {
                self.mode = Mode::Input(InputState::new(
                    t!("tui-prompt-db"),
                    self.app.db_path().display().to_string(),
                    InputAction::SetDbPath,
                ));
            }
            SettingKind::Backend => {
                // backends disponibles aujourd'hui : sqlite (flat/postgres/mysql au jalon suivant)
                // backends disponibles aujourd'hui : sqlite (flat/postgres/mysql au jalon suivant)
                let next = "sqlite";
                let mut cfg = grit_rs_core::config::Config::load();
                if let Err(e) = cfg.set_and_save("backend", next) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "backend", "value" => next));
                }
            }
            SettingKind::Readonly => {
                let cur = self.app.store.is_readonly();
                let mut cfg = grit_rs_core::config::Config::load();
                let v = if cur { "false" } else { "true" };
                if let Err(e) = cfg.set_and_save("readonly", v) {
                    self.error(e.to_string());
                } else {
                    self.info(t!("tui-cfg-saved", "key" => "readonly", "value" => v));
                }
            }
            SettingKind::Backup => {
                let mut p = self.app.db_path().as_os_str().to_os_string();
                p.push(".bak");
                let dest = PathBuf::from(p);
                match self.app.store.backup_to(&dest) {
                    Ok(()) => {
                        self.info(t!("tui-backup-done", "path" => dest.display().to_string()))
                    }
                    Err(e) => self.error(e.to_string()),
                }
            }
            SettingKind::WeekStart => self.cal_toggle_week_start(),
            SettingKind::HideCompleted => {
                self.hide_completed = !self.hide_completed;
                let v = if self.hide_completed { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("hide_completed", v) {
                    self.error(e.to_string());
                }
                self.reload();
            }
            SettingKind::SortMode => {
                self.cycle_sort_mode();
                let v = match self.sort_mode {
                    SortMode::Name => "name",
                    SortMode::Id => "id",
                    SortMode::Status => "status",
                    // `SortMode` is `#[non_exhaustive]` in mirt-core 0.6
                    _ => "name",
                };
                if let Err(e) = self.app.meta_set("sort_mode", v) {
                    self.error(e.to_string());
                }
                self.reload();
            }
            SettingKind::BottomPane => {
                self.show_stat = !self.show_stat;
                let v = if self.show_stat { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("show_stat", v) {
                    self.error(e.to_string());
                }
            }
            SettingKind::Holidays => {
                self.show_holidays = !self.show_holidays;
                let v = if self.show_holidays { "1" } else { "0" };
                if let Err(e) = self.app.meta_set("show_holidays", v) {
                    self.error(e.to_string());
                }
            }
            SettingKind::HolidayCountry => {
                self.holiday_country = self.holiday_country.next();
                if let Err(e) = self
                    .app
                    .meta_set("holiday_country", self.holiday_country.as_str())
                {
                    self.error(e.to_string());
                }
            }
        }
    }

    /// The graph as shown in the graph view: pruned by the collapsed
    /// subtrees and, when `graph_filter_open` is set, by completed subtrees
    /// (a completed node has all its children completed by backprop).
    /// In sub-DAG mode (`graph_show_all == false`), `graph_root` is always
    /// kept even when completed; in whole-DB mode every completed node is
    /// filtered.
    pub fn graph_view_graph(&self) -> Graph {
        let mut g = self.graph.clone();
        if self.graph_filter_open {
            let done: Vec<NodeId> = g
                .nodes()
                .keys()
                .copied()
                .filter(|&id| {
                    (self.graph_show_all || id != self.graph_root)
                        && self.graph.status(id) == Status::Completed
                })
                .collect();
            // `Graph::nodes` is private in mirt-core 0.6: rebuild via the
            // public `filter` (keeps links whose both endpoints are kept).
            g = self.graph.filter(|n| !done.contains(&n.id));
        }
        for &c in &self.graph_collapsed {
            if let Some(children) = g.nodes().get(&c).map(|n| n.children.clone()) {
                for ch in children {
                    let _ = g.unlink(c, ch);
                }
            }
        }
        g
    }

    /// Loads the tree of the cursor's date (keyboard: Enter in the calendar
    /// pane; mouse: click on a day cell). If a link/unlink/move is armed, the
    /// cursor's date is the target instead: the armed action is applied to it.
    pub fn cal_open_day(&mut self) {
        let d = date::format_date(&self.cal_cursor).to_string();
        if self.armed.is_some() {
            self.perform_armed_on_date(&d);
            return;
        }
        self.focus = Focus::Tree;
        self.set_view(&d);
    }

    /// Adds a task under the cursor's date.
    pub fn cal_add(&mut self) {
        let d = date::format_date(&self.cal_cursor).to_string();
        self.set_view(&d);
        self.mode = Mode::Input(InputState::new(
            t!("tui-new-task-for-date", "date" => d),
            String::new(),
            InputAction::AddChild,
        ));
    }

    /// Stats of every date node covered by the visible month grid (6 weeks
    /// from the grid anchor).
    pub fn cal_month_stats(&self) -> Vec<DateStat> {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).to_string();
        let to = date::format_date(&((anchor) + Duration::days(41))).to_string();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Stats of the 7 days of the cursor's week (issue #60 variante N1 strip).
    pub fn cal_week_stats(&self) -> Vec<DateStat> {
        let anchor = Self::week_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).to_string();
        let to = date::format_date(&(anchor + Duration::days(6))).to_string();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda window: [view date, view date + 30 days] as ISO strings (the
    /// window is anchored on the view, not on the calendar cursor, so moving
    /// the cursor never shifts the rows).
    fn agenda_window(&self) -> (String, String) {
        let from_d = Self::parse_view_date(&self.view);
        let from = date::format_date(&from_d).to_string();
        let to = date::format_date(&(from_d + Duration::days(30))).to_string();
        (from, to)
    }

    /// Agenda pane rows: date nodes with tasks in the agenda window.
    pub fn cal_agenda_rows(&self) -> Vec<DateStat> {
        let (from, to) = self.agenda_window();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda pane items (issue #62): one row per day of the window that has
    /// direct stats (date node), strict-intermediate interval tasks, or a due
    /// marker — merged chronologically — then (if any) a separator and one
    /// row per undated root node.
    pub fn agenda_items(&self) -> Vec<AgendaItem> {
        let (from, to) = self.agenda_window();
        let stats = self.app.date_stats(&from, &to).unwrap_or_default();
        let spanning = self.app.spanning_by_day(&from, &to).unwrap_or_default();
        let dues = self.app.due_days(&from, &to).unwrap_or_default();
        let mut days: BTreeMap<String, AgendaDay> = BTreeMap::new();
        fn day_entry<'a>(
            days: &'a mut BTreeMap<String, AgendaDay>,
            day: &str,
        ) -> &'a mut AgendaDay {
            days.entry(day.to_string()).or_insert_with(|| AgendaDay {
                day: day.to_string(),
                direct: None,
                spanning: Vec::new(),
                is_due: false,
            })
        }
        for s in stats {
            let date = s.date.clone();
            day_entry(&mut days, &date).direct = Some(s);
        }
        for sp in spanning {
            let day = sp.day.clone();
            day_entry(&mut days, &day).spanning = sp.tasks;
        }
        for d in dues {
            day_entry(&mut days, &d).is_due = true;
        }
        let mut items: Vec<AgendaItem> = days.into_values().map(AgendaItem::Date).collect();
        let roots = self.app.undated_root_stats().unwrap_or_default();
        if !roots.is_empty() {
            items.push(AgendaItem::Separator);
            items.extend(roots.into_iter().map(AgendaItem::Root));
        }
        items
    }

    /// Parent kinds (date root / undated root) of every date node covered by
    /// the visible month grid, for coloring the day cells.
    pub fn cal_month_kinds(&self) -> Vec<DateParentKinds> {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).to_string();
        let to = date::format_date(&((anchor) + Duration::days(41))).to_string();
        self.app.date_parent_kinds(&from, &to).unwrap_or_default()
    }

    /// Issue #62 : open interval tasks (strict intermediate days) and due days
    /// over the visible month grid, as (day → spanning task count, due days).
    pub fn cal_month_intervals(&self) -> (HashMap<String, usize>, HashSet<String>) {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).to_string();
        let to = date::format_date(&(anchor + Duration::days(41))).to_string();
        Self::interval_maps(&self.app, &from, &to)
    }

    /// Issue #62 : same as `cal_month_intervals` for the 7 days of the
    /// cursor's week (narrow week strip).
    pub fn cal_week_intervals(&self) -> (HashMap<String, usize>, HashSet<String>) {
        let anchor = Self::week_anchor(self.cal_cursor, self.week_monday);
        let from = date::format_date(&anchor).to_string();
        let to = date::format_date(&(anchor + Duration::days(6))).to_string();
        Self::interval_maps(&self.app, &from, &to)
    }

    /// Issue #62 : (day → open interval task count, due days) over [from, to].
    fn interval_maps(app: &App, from: &str, to: &str) -> (HashMap<String, usize>, HashSet<String>) {
        let spanning = app.spanning_by_day(from, to).unwrap_or_default();
        let dues = app.due_days(from, to).unwrap_or_default();
        let mut counts = HashMap::new();
        for d in spanning {
            counts.insert(d.day, d.tasks.len());
        }
        (counts, dues)
    }

    /// Move the agenda selection.
    pub fn cal_agenda_move(&mut self, delta: isize) {
        let len = self.agenda_items().len() as isize;
        if len == 0 {
            return;
        }
        self.agenda_sel = (self.agenda_sel as isize + delta).clamp(0, len - 1) as usize;
    }

    /// Opens the tree of the selected agenda row. If a link/unlink/move is
    /// armed, the row (date or undated root) is the target instead: the
    /// armed action is applied to it.
    pub fn cal_agenda_open(&mut self) {
        let items = self.agenda_items();
        let Some(item) = items.get(self.agenda_sel) else {
            return;
        };
        match item {
            AgendaItem::Date(d) => {
                // Jour avec nœud date ou jour intermédiaire d'intervalle
                // (date mock, issue #62) : même navigation.
                let day = d.day.clone();
                if self.armed.is_some() {
                    self.perform_armed_on_date(&day);
                    return;
                }
                if let Some(cd) = date::parse_date(&day) {
                    self.cal_cursor = cd;
                }
                self.focus = Focus::Tree;
                self.set_view(&day);
            }
            AgendaItem::Root(r) => {
                let sel = r.id.to_string();
                if self.armed.is_some() {
                    self.perform_armed_on_target(&sel);
                    return;
                }
                self.focus = Focus::Tree;
                self.set_view(&sel);
            }
            AgendaItem::Separator => {}
        }
    }

    /// Snaps the agenda selection to the row matching the cursor.
    pub fn cal_agenda_snap(&mut self) {
        let items = self.agenda_items();
        let cs = date::format_date(&self.cal_cursor).to_string();
        self.agenda_sel = items
            .iter()
            .position(|it| matches!(it, AgendaItem::Date(r) if r.day == cs))
            .or_else(|| {
                items
                    .iter()
                    .position(|it| matches!(it, AgendaItem::Date(r) if r.day > cs))
            })
            .unwrap_or(items.len().saturating_sub(1));
    }

    /// Mouse drag: in the graph view, pans the layout by the delta.
    pub fn handle_drag(&mut self, x: u16, y: u16, px: u16, py: u16) {
        if let Mode::Graph {
            sel,
            scroll_x,
            scroll_y,
        } = &mut self.mode
        {
            let max_x = self.graph_layout.as_ref().map(|l| l.w as u16).unwrap_or(0);
            let max_y = self.graph_layout.as_ref().map(|l| l.h as u16).unwrap_or(0);
            let dx = x as i32 - px as i32;
            let dy = y as i32 - py as i32;
            *scroll_x = (*scroll_x as i32 + dx).clamp(0, max_x as i32) as u16;
            *scroll_y = (*scroll_y as i32 + dy).clamp(0, max_y as i32) as u16;
            let n = self
                .graph_layout
                .as_ref()
                .map(|l| l.boxes.len())
                .unwrap_or(1)
                .max(1);
            *sel = (*sel).min(n - 1);
        }
    }

    /// Mouse click (cell-motion coordinates): a click on a calendar day loads
    /// that day's tree, a click on an agenda row selects + loads it, a click
    /// in the tree pane moves the selection.
    pub fn handle_click(&mut self, x: u16, y: u16) {
        // Vue graphe : clic sur une boîte = sélectionner le nœud ; si une
        // action est armée (L/u/m), le nœud cliqué en est la cible.
        if matches!(self.mode, Mode::Graph { .. }) {
            let (sx, sy) = match &self.mode {
                Mode::Graph {
                    scroll_x, scroll_y, ..
                } => (*scroll_x, *scroll_y),
                _ => unreachable!(),
            };
            let area = self.graph_area;
            let hit = self
                .graph_layout
                .as_ref()
                .and_then(|l| {
                    l.boxes.iter().enumerate().find(|(_, b)| {
                        let bx = area.x.saturating_add(b.x as u16).saturating_sub(sx);
                        let by = area.y.saturating_add(b.y as u16).saturating_sub(sy);
                        x >= bx && x < bx + b.w as u16 && y >= by && y < by + b.h as u16
                    })
                })
                .map(|(i, b)| (i, b.id));
            if let Some((i, id)) = hit {
                if let Mode::Graph { sel: s, .. } = &mut self.mode {
                    *s = i;
                }
                if self.armed.is_some() {
                    self.perform_armed_on_target(&id.to_string());
                    self.refresh_graph();
                    if let Mode::Graph { sel: s, .. } = &mut self.mode {
                        let n = self
                            .graph_layout
                            .as_ref()
                            .map(|l| l.boxes.len())
                            .unwrap_or(1)
                            .max(1);
                        *s = (*s).min(n - 1);
                    }
                }
            }
            return; // clics en vue graphe : hors boîtes = ignorés
        }
        for (r, d) in self.cal_cells.clone() {
            if x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height {
                self.cal_cursor = d;
                self.cal_agenda_snap();
                self.cal_open_day();
                return;
            }
        }
        for (r, i) in self.agenda_cells.clone() {
            if x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height {
                self.agenda_sel = i;
                self.cal_agenda_open();
                return;
            }
        }
        let ta = self.tree_area;
        if ta.width > 0 && x >= ta.x && x < ta.x + ta.width && y > ta.y && y < ta.y + ta.height {
            let idx = self.scroll + (y - ta.y - 1) as usize;
            if idx < self.rows.len() {
                self.selected = idx;
                self.focus = Focus::Tree;
            }
        }
    }
}

/// Adds `delta` months to `d`, clamping the day to the target month's length.
fn add_months_clamped(d: Date, delta: i32) -> Date {
    let m = d.month() as i32 + delta;
    let y = d.year() + (m - 1).div_euclid(12);
    let m = (m - 1).rem_euclid(12) + 1;
    let first = date::ymd_i32(y, m as u32, 1).expect("first of month is valid");
    let next = if m == 12 {
        date::ymd_i32(y + 1, 1, 1).expect("Jan 1st is valid")
    } else {
        date::ymd_i32(y, m as u32 + 1, 1).expect("first of next month is valid")
    };
    let day = (d.day() as i64).min((next - first).whole_days()) as u32;
    date::ymd_i32(y, m as u32, day).expect("clamped day is valid")
}
