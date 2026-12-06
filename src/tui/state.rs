//! TUI state: visible rows, selection, modes and actions.

use std::collections::HashSet;
use std::path::Path;

use chrono::{Datelike, Duration, NaiveDate};

use crate::app::{App, AppError, Resolved};
use crate::model::{today, Graph, NodeId, Status};
use crate::store::DateStat;
use crate::text::SortMode;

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
    Help,
    Quit,
}

impl PalCmd {
    pub fn label(&self) -> &'static str {
        match self {
            PalCmd::AddChild => "add child (a)",
            PalCmd::AddRoot => "add root (A)",
            PalCmd::Rename => "rename (r)",
            PalCmd::Alias => "set alias (e)",
            PalCmd::Check => "check",
            PalCmd::Uncheck => "uncheck",
            PalCmd::Link => "link from selected (L)",
            PalCmd::Unlink => "unlink from selected (u)",
            PalCmd::Move => "move selected to new parent (m)",
            PalCmd::HideCompleted => "toggle hide completed (C)",
            PalCmd::SortMode => "cycle sort mode: name/id/status (O)",
            PalCmd::GraphView => "graph view of selection (w)",
            PalCmd::Delete => "delete (d)",
            PalCmd::DeleteRecursive => "delete recursive (D)",
            PalCmd::Import => "import file (i)",
            PalCmd::ViewNode => "view node... (v)",
            PalCmd::Today => "view today (T)",
            PalCmd::Dates => "pick date (t)",
            PalCmd::Stat => "toggle stat panel (s)",
            PalCmd::Filter => "filter... (/)",
            PalCmd::Reload => "reload (R)",
            PalCmd::Calendar => "calendar view (c)",
            PalCmd::Help => "help (?)",
            PalCmd::Quit => "quit (q)",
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
            PalCmd::Help,
            PalCmd::Quit,
        ]
    }
}

/// Sub-view of the calendar mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalSub {
    /// Month grid: one cell per day, with the date node's open/total counts.
    Month,
    /// Agenda: list of date nodes with tasks, in a sliding window from the
    /// cursor (window grows by 30 days when the selection nears its end).
    Agenda,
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
    /// Calendar view over the date nodes: month grid or agenda list.
    Calendar {
        sub: CalSub,
        cursor: NaiveDate,
        week_monday: bool,
        agenda_end: NaiveDate,
        sel: usize,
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
    pub message: Option<Message>,
    pub show_stat: bool,
    pub armed: Option<Armed>,
    pub sort_mode: SortMode,
    pub hide_completed: bool,
    pub graph_layout: Option<crate::graphviz::Layout>,
    pub graph_root: NodeId,
}

impl Tui {
    pub fn new(app: App, view: String) -> Self {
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
            message: None,
            show_stat: false,
            armed: None,
            sort_mode: SortMode::Name,
            hide_completed: false,
            graph_layout: None,
            graph_root: 0,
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
            if let Some(v) = c.visible {
                if !v.contains(&id) {
                    return;
                }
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
        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        if self.rows.is_empty() {
            self.selected = 0;
        }
    }

    pub fn selected_id(&self) -> Option<NodeId> {
        self.rows.get(self.selected).map(|r| r.id)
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
                self.collapsed.clear();
                self.reload();
                self.info(format!("view: {sel}"));
            }
            Ok(None) => self.error("node does not exist"),
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    // ----- actions -----

    pub fn toggle_check(&mut self) {
        let Some(id) = self.selected_id() else { return };
        let status = self.graph.status(id);
        let sel = id.to_string();
        let r = if status == Status::Completed {
            self.app.uncheck(&sel)
        } else {
            self.app.check(&sel)
        };
        match r {
            Ok(()) => {
                self.info(format!(
                    "{} {}",
                    if status == Status::Completed {
                        "unchecked"
                    } else {
                        "checked"
                    },
                    id
                ));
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
            self.info(format!("collapsed {}", row.id));
        } else {
            self.collapsed.insert(row.id);
            self.info(format!("expanded {}", row.id));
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
                self.info(format!("filter: {}", self.filter.as_deref().unwrap()));
            }
            return;
        }
        if text.is_empty() {
            self.mode = Mode::Normal;
            return;
        }
        match state.action {
            InputAction::AddChild => {
                let parent = self
                    .selected_id()
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| self.view.clone());
                match self.app.add_child(&text, &parent) {
                    Ok((id, _pid)) => {
                        self.info(format!("added ({id}) {text}"));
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
                    self.info(format!("added root ({id}) {text}"));
                    self.reload();
                    self.select_id(id);
                }
                Err(e) => self.error(Self::err_text(&e)),
            },
            InputAction::Rename => {
                let Some(id) = self.selected_id() else { return };
                match self.app.rename(&id.to_string(), &text) {
                    Ok(()) => {
                        self.info(format!("renamed ({id}) -> {text}"));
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
                        self.info(format!("alias of ({id}) set"));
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
                        self.info(format!("imported {} tree(s)", ids.len()));
                        self.reload();
                    }
                    Err(e) => self.error(e),
                }
            }
            InputAction::ViewNode => self.set_view(&text),
            InputAction::Filter => {
                self.filter = Some(text.clone());
                self.rebuild_rows();
                self.info(format!("filter: {text}"));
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
                self.info(format!("removed {n} node(s) from ({id})"));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    pub fn arm(&mut self, armed: Armed) {
        self.armed = Some(armed);
        let msg = match armed {
            Armed::Link(id) => format!("link from ({id}) — Enter on target, Esc to cancel"),
            Armed::Unlink(id) => format!("unlink from ({id}) — Enter on target, Esc to cancel"),
            Armed::Move { node, origin } => format!(
                "move ({node}) from {} — Enter on new parent, Esc to cancel",
                origin
                    .map(|o| format!("({o})"))
                    .unwrap_or_else(|| "root".into())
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
                self.info(format!("done: {armed:?} -> ({target})"));
                self.reload();
            }
            Err(e) => self.error(Self::err_text(&e)),
        }
    }

    /// Enters the graph view for the currently selected node (or the view root).
    pub fn enter_graph(&mut self) {
        let root = self.selected_id().unwrap_or(self.view_id);
        if self.graph.get(root).is_none() {
            self.error("node does not exist");
            return;
        }
        self.graph_root = root;
        self.graph_layout = Some(crate::graphviz::layout(&self.graph, root));
        self.mode = Mode::Graph {
            sel: 0,
            scroll_x: 0,
            scroll_y: 0,
        };
        self.info(format!(
            "vue graphe de ({root}) — w/Échap: retour, Entrée: voir dans l'arbre"
        ));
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
            self.graph_layout = Some(crate::graphviz::layout(&self.graph, self.graph_root));
        }
    }

    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = match self.sort_mode {
            SortMode::Name => SortMode::Id,
            SortMode::Id => SortMode::Status,
            SortMode::Status => SortMode::Name,
        };
        self.info(format!("tri: {:?}", self.sort_mode));
        self.graph.sort_children(self.sort_mode);
        self.rebuild_rows();
    }

    pub fn toggle_hide_completed(&mut self) {
        self.hide_completed = !self.hide_completed;
        self.info(if self.hide_completed {
            "cochés masqués"
        } else {
            "cochés visibles"
        });
        self.rebuild_rows();
    }

    pub fn date_list(&self) -> Vec<String> {
        let mut dates: Vec<String> = self
            .app
            .date_nodes()
            .ok()
            .unwrap_or_default()
            .iter()
            .filter_map(|g| {
                g.all_ids()
                    .first()
                    .and_then(|i| g.get(*i))
                    .map(|n| n.name.clone())
            })
            .collect();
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
        if let Some(d) = next {
            if d != cur {
                self.set_view(&d);
            }
        }
    }

    // ----- calendar mode -----

    fn parse_view_date(view: &str) -> NaiveDate {
        NaiveDate::parse_from_str(view, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::parse_from_str(&today(), "%Y-%m-%d").unwrap())
    }

    /// Enters the calendar mode on the current view's date (or today).
    pub fn enter_calendar(&mut self) {
        let cursor = Self::parse_view_date(&self.view);
        let week_monday =
            self.app.meta_get("week_start").ok().flatten().as_deref() != Some("sunday");
        let agenda_end = cursor + Duration::days(30);
        self.mode = Mode::Calendar {
            sub: CalSub::Month,
            cursor,
            week_monday,
            agenda_end,
            sel: 0,
        };
    }

    pub fn cal_sub(&self) -> CalSub {
        match &self.mode {
            Mode::Calendar { sub, .. } => *sub,
            _ => CalSub::Month,
        }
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
        if let Mode::Calendar { cursor, .. } = &mut self.mode {
            *cursor += Duration::days(days);
        }
    }

    pub fn cal_step_month(&mut self, delta: i32) {
        if let Mode::Calendar { cursor, .. } = &mut self.mode {
            *cursor = add_months_clamped(*cursor, delta);
        }
    }

    pub fn cal_today(&mut self) {
        if let Mode::Calendar { cursor, .. } = &mut self.mode {
            *cursor = Self::parse_view_date(&today());
        }
    }

    pub fn cal_toggle_week_start(&mut self) {
        let mut new_val = "monday";
        if let Mode::Calendar { week_monday, .. } = &mut self.mode {
            *week_monday = !*week_monday;
            if !*week_monday {
                new_val = "sunday";
            }
        }
        if let Err(e) = self.app.meta_set("week_start", new_val) {
            self.error(e.to_string());
        }
    }

    pub fn cal_set_sub(&mut self, sub: CalSub) {
        if let Mode::Calendar { sub: s, sel, .. } = &mut self.mode {
            *s = sub;
            *sel = 0;
        }
    }

    /// Opens the tree of the cursor's date and returns to the normal view.
    pub fn cal_open_day(&mut self) {
        if let Mode::Calendar { cursor, .. } = &self.mode {
            let d = cursor.format("%Y-%m-%d").to_string();
            self.mode = Mode::Normal;
            self.set_view(&d);
        }
    }

    /// Adds a task under the cursor's date.
    pub fn cal_add(&mut self) {
        if let Mode::Calendar { cursor, .. } = &self.mode {
            let d = cursor.format("%Y-%m-%d").to_string();
            self.set_view(&d);
            self.mode = Mode::Input(InputState {
                prompt: format!("nouvelle tâche pour le {d} :"),
                buf: String::new(),
                action: InputAction::AddChild,
            });
        }
    }

    /// Stats of every date node covered by the visible month grid (6 weeks
    /// from the grid anchor).
    pub fn cal_month_stats(&self) -> Vec<DateStat> {
        if let Mode::Calendar {
            cursor,
            week_monday,
            ..
        } = &self.mode
        {
            let anchor = Self::month_anchor(*cursor, *week_monday);
            let from = anchor.format("%Y-%m-%d").to_string();
            let to = (anchor + Duration::days(41)).format("%Y-%m-%d").to_string();
            return self.app.date_stats(&from, &to).unwrap_or_default();
        }
        Vec::new()
    }

    /// Rows of the agenda: date nodes with tasks in `[cursor, agenda_end]`.
    pub fn cal_agenda_rows(&self) -> Vec<DateStat> {
        if let Mode::Calendar {
            cursor, agenda_end, ..
        } = &self.mode
        {
            let from = cursor.format("%Y-%m-%d").to_string();
            let to = agenda_end.format("%Y-%m-%d").to_string();
            return self.app.date_stats(&from, &to).unwrap_or_default();
        }
        Vec::new()
    }

    /// Moves the agenda selection; the cursor follows the selected row and
    /// the window grows by 30 days when the selection nears its end.
    pub fn cal_agenda_move(&mut self, delta: isize) {
        let rows = self.cal_agenda_rows();
        if let Mode::Calendar {
            sel,
            cursor,
            agenda_end,
            ..
        } = &mut self.mode
        {
            let len = rows.len() as isize;
            let ns = if len == 0 {
                0
            } else {
                (*sel as isize + delta).clamp(0, len - 1) as usize
            };
            *sel = ns;
            if let Some(r) = rows.get(ns) {
                if let Ok(d) = NaiveDate::parse_from_str(&r.date, "%Y-%m-%d") {
                    *cursor = d;
                }
            }
            if len > 3 && ns as isize >= len - 3 {
                *agenda_end += Duration::days(30);
            }
        }
    }

    /// Snaps the agenda selection to the row matching the cursor.
    pub fn cal_agenda_snap(&mut self) {
        let rows = self.cal_agenda_rows();
        if let Mode::Calendar { cursor, sel, .. } = &mut self.mode {
            let cs = cursor.format("%Y-%m-%d").to_string();
            *sel = rows
                .iter()
                .position(|r| r.date == cs)
                .or_else(|| rows.iter().position(|r| r.date > cs))
                .unwrap_or(rows.len().saturating_sub(1));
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
