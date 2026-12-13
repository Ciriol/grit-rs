//! TUI state: visible rows, selection, modes and actions.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chrono::{Datelike, Duration, NaiveDate};
use ratatui::layout::Rect;

use crate::theme;
use grit_rs_core::app::{App, AppError, Resolved, UndatedRootStat};
use grit_rs_core::model::{Graph, NodeId, Status, today};
use grit_rs_core::store::{DateParentKinds, DateStat};
use grit_rs_core::t;
use grit_rs_core::text::SortMode;

/// One row of the agenda pane: a date, the "undated roots" separator, or an
/// undated root node.
#[derive(Debug, Clone)]
pub enum AgendaItem {
    Date(DateStat),
    Separator,
    Root(UndatedRootStat),
}

#[derive(Debug, Clone)]
pub struct Row {
    pub id: NodeId,
    pub depth: usize,
    /// For each ancestor level: true if more siblings follow at that level.
    pub guides: Vec<bool>,
    pub is_last: bool,
    pub has_children: bool,
    pub multi_parent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Armed {
    Link(NodeId),
    Unlink(NodeId),
    /// Move `node` away from `origin` (None if root) onto the target row.
    Move {
        node: NodeId,
        origin: Option<NodeId>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    AddChild,
    AddRoot,
    Rename,
    Alias,
    ImportFile,
    ViewNode,
    Filter,
}

#[derive(Debug, Clone)]
pub struct InputState {
    pub prompt: String,
    pub buf: String,
    pub action: InputAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmAction {
    Delete,
    DeleteRecursive,
}

#[derive(Debug, Clone)]
pub struct ConfirmState {
    pub prompt: String,
    pub action: ConfirmAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalCmd {
    AddChild,
    AddRoot,
    Rename,
    Alias,
    Check,
    Uncheck,
    Link,
    Unlink,
    Move,
    HideCompleted,
    SortMode,
    GraphView,
    Delete,
    DeleteRecursive,
    Import,
    ViewNode,
    Today,
    Dates,
    Stat,
    Filter,
    Reload,
    Calendar,
    AgendaFocus,
    Theme,
    Settings,
    Help,
    Quit,
}

impl PalCmd {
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
    Tree,
    Calendar,
    Agenda,
}

impl Focus {
    pub fn name(&self) -> String {
        match self {
            Focus::Tree => t!("focus-tree"),
            Focus::Calendar => t!("focus-calendar"),
            Focus::Agenda => t!("focus-agenda"),
        }
    }

    pub fn next(&self) -> Focus {
        match self {
            Focus::Tree => Focus::Calendar,
            Focus::Calendar => Focus::Agenda,
            Focus::Agenda => Focus::Tree,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Mode {
    Normal,
    /// Layered digraph view (fig2-style) of `graph_root`'s sub-DAG.
    Graph {
        sel: usize,
        scroll_x: u16,
        scroll_y: u16,
    },
    Input(InputState),
    Confirm(ConfirmState),
    Help,
    Dates {
        items: Vec<String>,
        selected: usize,
    },
    Palette {
        query: String,
        selected: usize,
    },
    /// Settings overlay (key `S` / `:settings`): list of rows, `sel` is the
    /// selected row index.
    Settings {
        sel: usize,
    },
}

/// The three top-level mods shown as tabs in the header. `Graph` and `Settings`
/// are overlay mods on top of the dashboard (`Normal`); transient overlays
/// (Help, Palette, …) keep the underlying mod highlighted via `last_mod`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mod {
    Dashboard,
    Graph,
    Settings,
}

impl Mod {
    pub fn name(&self) -> String {
        match self {
            Mod::Dashboard => t!("tui-mod-dashboard"),
            Mod::Graph => t!("tui-mod-graph"),
            Mod::Settings => t!("tui-mod-settings"),
        }
    }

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
    Theme,
    Lang,
    DbPath,
    Backup,
    WeekStart,
    HideCompleted,
    SortMode,
    BottomPane,
}

/// A rendered settings row: localized label, current value, action.
#[derive(Debug, Clone)]
pub struct SettingRow {
    pub kind: SettingKind,
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub text: String,
    pub error: bool,
}

pub struct Tui {
    pub app: App,
    pub view: String,
    pub view_id: NodeId,
    pub graph: Graph,
    pub rows: Vec<Row>,
    pub selected: usize,
    pub scroll: usize,
    pub collapsed: HashSet<NodeId>,
    pub filter: Option<String>,
    pub mode: Mode,
    /// Last mod entered (Graph/Settings); lets transient overlays keep the
    /// right tab highlighted in the header.
    pub last_mod: Mod,
    pub message: Option<Message>,
    pub show_stat: bool,
    pub armed: Option<Armed>,
    pub sort_mode: SortMode,
    pub hide_completed: bool,
    pub graph_layout: Option<grit_rs_core::graphviz::Layout>,
    pub graph_root: NodeId,
    // dashboard state
    pub focus: Focus,
    pub cal_cursor: NaiveDate,
    pub week_monday: bool,
    pub agenda_sel: usize,
    /// Calendar cell rects (rendered) for mouse hit-testing: (rect, date).
    pub cal_cells: Vec<(Rect, NaiveDate)>,
    /// Tree pane area (rendered) for mouse hit-testing.
    pub tree_area: Rect,
    /// Agenda row rects (rendered): (rect, row index).
    pub agenda_cells: Vec<(Rect, usize)>,
    /// Root nodes without a date, merged into the tree pane when the view is
    /// a date node; `undated_marker` is the row index of the separator.
    pub undated_roots: Vec<NodeId>,
    pub undated_marker: Option<usize>,
    /// Explicit language override (`--lang` / `GRIT_LANG`); wins over meta
    /// `lang` when set.
    pub lang_explicit: Option<String>,
    // graph view state
    /// Collapsed subtrees in the graph view (children not rendered).
    pub graph_collapsed: HashSet<NodeId>,
    /// Graph view filter: only open (uncompleted) tasks are rendered.
    pub graph_filter_open: bool,
    /// Graph pane inner area (rendered) for mouse hit-testing.
    pub graph_area: Rect,
}

impl Tui {
    pub fn new(app: App, view: String) -> Self {
        let cal_cursor = Self::parse_view_date(&view);
        let week_monday = app.meta_get("week_start").ok().flatten().as_deref() != Some("sunday");
        let hide_completed = app.meta_get("hide_completed").ok().flatten().as_deref() == Some("1");
        let show_stat = app.meta_get("show_stat").ok().flatten().as_deref() == Some("1");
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
            graph_area: Rect::default(),
        };
        tui.reload();
        tui
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.message = Some(Message {
            text: text.into(),
            error: false,
        });
    }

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
                for (id, n) in g.nodes {
                    self.graph.nodes.entry(id).or_insert(n);
                }
            }
        }
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    pub fn rebuild_rows(&mut self) {
        let mut rows = Vec::new();
        let filter = self.filter.clone();
        // When filtering, show matching nodes plus their ancestors.
        let visible: Option<HashSet<NodeId>> = filter.as_ref().map(|f| {
            let f = f.to_lowercase();
            let mut set: HashSet<NodeId> = self
                .graph
                .nodes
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

    pub fn selected_id(&self) -> Option<NodeId> {
        // id -1 is the "undated roots" separator row, not a real node
        // (id 0 stays valid: mock date node of an empty view)
        self.rows
            .get(self.selected)
            .filter(|r| r.id >= 0)
            .map(|r| r.id)
    }

    pub fn move_sel(&mut self, delta: isize) {
        let len = self.rows.len();
        if len == 0 {
            return;
        }
        let cur = self.selected as isize;
        let next = (cur + delta).clamp(0, len as isize - 1) as usize;
        self.selected = next;
    }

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

    pub fn do_input(&mut self, state: &InputState) {
        let text = state.buf.trim().to_string();
        if state.action == InputAction::Filter {
            self.filter = if text.is_empty() { None } else { Some(text) };
            self.rebuild_rows();
            self.mode = Mode::Normal;
            if self.filter.is_some() {
                self.info(t!("tui-filter", "f" => self.filter.as_deref().unwrap()));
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
            InputAction::Filter => {
                self.filter = Some(text.clone());
                self.rebuild_rows();
                self.info(t!("tui-filter", "f" => text));
            }
        }
        self.mode = Mode::Normal;
    }

    pub fn select_id(&mut self, id: NodeId) {
        if let Some(pos) = self.rows.iter().position(|r| r.id == id) {
            self.selected = pos;
        }
    }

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

    /// Enters the graph view for the currently selected node (or the view root).
    pub fn enter_graph(&mut self) {
        let root = self.selected_id().unwrap_or(self.view_id);
        if self.graph.get(root).is_none() {
            self.error(t!("err-node-not-found"));
            return;
        }
        self.graph_root = root;
        let g = self.graph_view_graph();
        self.graph_layout = Some(grit_rs_core::graphviz::layout(&g, root));
        self.last_mod = Mod::Graph;
        self.mode = Mode::Graph {
            sel: 0,
            scroll_x: 0,
            scroll_y: 0,
        };
        self.info(t!("tui-graph-view-info", "root" => root));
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
            let g = self.graph_view_graph();
            self.graph_layout = Some(grit_rs_core::graphviz::layout(&g, self.graph_root));
        }
    }

    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = match self.sort_mode {
            SortMode::Name => SortMode::Id,
            SortMode::Id => SortMode::Status,
            SortMode::Status => SortMode::Name,
        };
        self.info(t!("tui-sort-info", "mode" => format!("{:?}", self.sort_mode)));
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    pub fn toggle_hide_completed(&mut self) {
        self.hide_completed = !self.hide_completed;
        self.info(if self.hide_completed {
            t!("tui-checked-hidden")
        } else {
            t!("tui-checked-shown")
        });
        self.rebuild_rows();
    }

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

    pub fn parse_view_date(view: &str) -> NaiveDate {
        NaiveDate::parse_from_str(view, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::parse_from_str(&today(), "%Y-%m-%d").unwrap())
    }

    pub fn focus_next(&mut self) {
        self.focus = self.focus.next();
    }

    /// First cell of the month grid: the week-start day on or before the
    /// 1st of the cursor's month.
    pub fn month_anchor(cursor: NaiveDate, week_monday: bool) -> NaiveDate {
        let first = cursor.with_day(1).unwrap();
        let wd = first.weekday().num_days_from_monday() as i64; // Mon=0 .. Sun=6
        let offset = if week_monday { wd } else { (wd + 1) % 7 };
        first - Duration::days(offset)
    }

    pub fn cal_move_days(&mut self, days: i64) {
        self.cal_cursor += Duration::days(days);
        self.cal_agenda_snap();
    }

    pub fn cal_step_month(&mut self, delta: i32) {
        self.cal_cursor = add_months_clamped(self.cal_cursor, delta);
        self.cal_agenda_snap();
    }

    pub fn cal_today(&mut self) {
        self.cal_cursor = Self::parse_view_date(&today());
        self.cal_agenda_snap();
    }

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
                self.info(self.app.db_path().display().to_string());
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
        }
    }

    /// The graph as shown in the graph view: pruned by the collapsed
    /// subtrees and, when `graph_filter_open` is set, by completed subtrees
    /// (a completed node has all its children completed by backprop).
    pub fn graph_view_graph(&self) -> Graph {
        let mut g = self.graph.clone();
        if self.graph_filter_open {
            let done: Vec<NodeId> = g
                .nodes
                .keys()
                .copied()
                .filter(|&id| id != self.graph_root && self.graph.status(id) == Status::Completed)
                .collect();
            for id in done {
                if let Some(n) = g.nodes.remove(&id) {
                    for p in n.parents {
                        if let Some(pn) = g.nodes.get_mut(&p) {
                            pn.children.retain(|&c| c != id);
                        }
                    }
                    for c in n.children {
                        if let Some(cn) = g.nodes.get_mut(&c) {
                            cn.parents.retain(|&p| p != id);
                        }
                    }
                }
            }
        }
        for &c in &self.graph_collapsed {
            if let Some(n) = g.nodes.get(&c) {
                let children = n.children.clone();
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
        let d = self.cal_cursor.format("%Y-%m-%d").to_string();
        if self.armed.is_some() {
            self.perform_armed_on_date(&d);
            return;
        }
        self.focus = Focus::Tree;
        self.set_view(&d);
    }

    /// Adds a task under the cursor's date.
    pub fn cal_add(&mut self) {
        let d = self.cal_cursor.format("%Y-%m-%d").to_string();
        self.set_view(&d);
        self.mode = Mode::Input(InputState {
            prompt: t!("tui-new-task-for-date", "date" => d),
            buf: String::new(),
            action: InputAction::AddChild,
        });
    }

    /// Stats of every date node covered by the visible month grid (6 weeks
    /// from the grid anchor).
    pub fn cal_month_stats(&self) -> Vec<DateStat> {
        let anchor = Self::month_anchor(self.cal_cursor, self.week_monday);
        let from = anchor.format("%Y-%m-%d").to_string();
        let to = (anchor + Duration::days(41)).format("%Y-%m-%d").to_string();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda pane rows: date nodes with tasks in the 30 days from the
    /// current view's date (the window is anchored on the view, not on the
    /// calendar cursor, so moving the cursor never shifts the rows).
    pub fn cal_agenda_rows(&self) -> Vec<DateStat> {
        let from_d = Self::parse_view_date(&self.view);
        let from = from_d.format("%Y-%m-%d").to_string();
        let to = (from_d + Duration::days(30)).format("%Y-%m-%d").to_string();
        self.app.date_stats(&from, &to).unwrap_or_default()
    }

    /// Agenda pane items: the date rows, then (if any) a separator and one
    /// row per undated root node.
    pub fn agenda_items(&self) -> Vec<AgendaItem> {
        let mut items: Vec<AgendaItem> = self
            .cal_agenda_rows()
            .into_iter()
            .map(AgendaItem::Date)
            .collect();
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
        let from = anchor.format("%Y-%m-%d").to_string();
        let to = (anchor + Duration::days(41)).format("%Y-%m-%d").to_string();
        self.app.date_parent_kinds(&from, &to).unwrap_or_default()
    }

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
            AgendaItem::Date(r) => {
                let d = r.date.clone();
                if self.armed.is_some() {
                    self.perform_armed_on_date(&d);
                    return;
                }
                if let Ok(cd) = NaiveDate::parse_from_str(&d, "%Y-%m-%d") {
                    self.cal_cursor = cd;
                }
                self.focus = Focus::Tree;
                self.set_view(&d);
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
        let cs = self.cal_cursor.format("%Y-%m-%d").to_string();
        self.agenda_sel = items
            .iter()
            .position(|it| matches!(it, AgendaItem::Date(r) if r.date == cs))
            .or_else(|| {
                items
                    .iter()
                    .position(|it| matches!(it, AgendaItem::Date(r) if r.date > cs))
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
fn add_months_clamped(d: NaiveDate, delta: i32) -> NaiveDate {
    let m = d.month() as i32 + delta;
    let y = d.year() + (m - 1).div_euclid(12);
    let m = (m - 1).rem_euclid(12) + 1;
    let first = NaiveDate::from_ymd_opt(y, m as u32, 1).unwrap();
    let next = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(y, m as u32 + 1, 1).unwrap()
    };
    let day = d.day().min((next - first).num_days() as u32);
    NaiveDate::from_ymd_opt(y, m as u32, day).unwrap()
}
