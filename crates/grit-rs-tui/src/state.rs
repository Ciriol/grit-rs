//! TUI state: visible rows, selection, modes and actions.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use grit_rs_core::date::{self, Date, Duration, today_or_utc};
use ratatui::layout::Rect;

use crate::theme;
use grit_rs_core::app::{
    AddOptions, App, AppError, MeetingTask, Resolved, SpanningTask, UndatedRootStat,
};
use grit_rs_core::model::{Graph, GritGraphExt, LinkRole, NodeId, Status, is_date_node};
use grit_rs_core::store::{DateParentKinds, DateStat};
use grit_rs_core::t;
use grit_rs_core::text::SortMode;

// Domain impl blocks (refactor: the former single `impl Tui` is split by domain).
pub(crate) mod calendar;
pub(crate) mod graph;
pub(crate) mod input;
pub(crate) mod settings;
pub(crate) mod tree;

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
    /// Meetings with start/end instants projected onto this day.
    pub meetings: Vec<MeetingTask>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// What an input overlay does on submit.
pub enum InputAction {
    /// Add a child: name, then optional due/at/until/category fields.
    AddChild,
    /// Optional due-date field of the add form.
    AddDue,
    /// Optional meeting-start field of the add form.
    AddAt,
    /// Optional meeting-end field of the add form.
    AddUntil,
    /// Optional category field of the add form.
    AddCategory,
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

/// Values collected by the sequential add-child form.
#[derive(Debug, Clone)]
pub struct AddDraft {
    /// Selected parent selector; today is only the no-selection fallback.
    pub parent: String,
    /// Task name.
    pub name: String,
    /// Optional exact due day.
    pub due: Option<String>,
    /// Optional meeting start.
    pub at: Option<String>,
    /// Optional meeting end.
    pub until: Option<String>,
    /// Optional reusable category.
    pub category: Option<String>,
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
    /// Values being collected by the sequential add-child form.
    pub add_draft: Option<AddDraft>,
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
            add_draft: None,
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

    pub(crate) fn err_text(e: &AppError) -> String {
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
                self.view = today_or_utc();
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
        let view_is_date = is_date_node(&self.graph, self.view_id);
        if view_is_date {
            // Use the store root id of each undated root: `get_graph` is a
            // bidirectional BFS, so a cross-linked component may contain
            // several parentless nodes and picking one via HashMap iteration
            // made the undated-roots list random (and duplicated) per reload.
            for (rid, g) in self.app.roots_with_ids().unwrap_or_default() {
                self.undated_roots.push(rid);
                // mirt-core 0.18 keeps adjacency in Graph, not in cloned Nodes:
                // merge links as well as payloads when combining root components.
                if grit_rs_core::model::merge_graph(&mut self.graph, &g).is_err() {
                    self.error(t!("err-link-unknown"));
                }
            }
        }
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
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

    /// Select a row by node id.
    pub fn select_id(&mut self, id: NodeId) {
        if let Some(pos) = self.rows.iter().position(|r| r.id == id) {
            self.selected = pos;
        }
    }

    /// Parse a view selector as a date.
    pub fn parse_view_date(view: &str) -> Date {
        date::parse_date(view)
            .or_else(|| {
                date::parse_stamp(view)
                    .and_then(|stamp| date::stamp_day_bounds(&stamp))
                    .map(|(start, _)| start)
            })
            .unwrap_or_else(|| date::parse_date(&today_or_utc()).expect("today() is a valid date"))
    }
}
