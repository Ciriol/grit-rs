//! Business logic layer, mirroring the Go `app` package: selectors
//! (id / date / alias), node operations and tree import.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::BufRead;
use std::path::{Path, PathBuf};

use crate::config::BackendConfig;
use crate::date::{self, Duration};
use crate::flatfile::FlatFileStore;
use crate::model::{
    Graph, LinkRole, Node, NodeId, NodeKind, TreeSpec, is_date_name, is_date_node, link_role_key,
    node_kind_key, validate_node_alias, validate_node_name,
};
use crate::store::{DateParentKinds, DateStat, NodeRow, OpenMode, Storage, Store, StoreError};
use crate::t;

/// One undated root node with the counters of its subtree (`total`, recursive;
/// `open` = still uncompleted), for the agenda pane's undated section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndatedRootStat {
    /// ? (see source).
    pub id: NodeId,
    /// ? (see source).
    pub name: String,
    /// ? (see source).
    pub total: i64,
    /// ? (see source).
    pub open: i64,
}

// --- Issue #62: type aliases (clippy::type_complexity) ---

/// Link roles keyed by (origin, dest) node ids.
type RolesMap = HashMap<(NodeId, NodeId), LinkRole>;

/// Role-tagged direct date parents per task id: (ISO date, role) pairs.
type DateRolesMap = HashMap<NodeId, Vec<(String, LinkRole)>>;

/// One direct date parent: (node id, stamp name).
type DateParent = (NodeId, String);

/// Role-tagged direct date parents used by validation and interval queries.
#[derive(Clone, Default)]
struct DateRoleParents {
    declared: Option<DateParent>,
    due: Option<DateParent>,
    start: Option<DateParent>,
    end: Option<DateParent>,
}

/// One open task spanning an interval [declared, due] (issue #62).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanningTask {
    /// Node id of the task (CLI selectors are id|date|alias).
    pub id: NodeId,
    /// Display name of the task.
    pub name: String,
    /// Due date (YYYY-MM-DD) of the task.
    pub due: String,
}

/// Open interval tasks appearing on one day (issue #62).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySpanning {
    /// Day (YYYY-MM-DD) on which the tasks appear.
    pub day: String,
    /// Open interval tasks spanning this day.
    pub tasks: Vec<SpanningTask>,
}

/// One meeting task projected onto an agenda day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetingTask {
    /// Node id of the meeting task.
    pub id: NodeId,
    /// Display name.
    pub name: String,
    /// Start instant stamp, when present.
    pub start: Option<String>,
    /// End instant stamp, when present.
    pub end: Option<String>,
}

/// Meetings appearing on one agenda day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DayMeetings {
    /// Day (YYYY-MM-DD) on which the meetings appear.
    pub day: String,
    /// Meetings on this day, sorted by start instant then id.
    pub meetings: Vec<MeetingTask>,
}

#[derive(Debug, thiserror::Error)]
/// Application-level error (user-facing, i18n messages).
pub enum AppError {
    #[error("{0}")]
    /// ? (see source).
    NotFound(String),
    #[error("{0}")]
    /// ? (see source).
    Forbidden(String),
    #[error("{0}")]
    /// ? (see source).
    InvalidSelector(String),
    #[error("{0}")]
    /// ? (see source).
    InvalidName(String),
    #[error("{0}")]
    /// ? (see source).
    Ical(String),
    #[error(transparent)]
    /// ? (see source).
    Store(#[from] StoreError),
}

fn parse_stamp(value: &str) -> Result<date::Stamp, AppError> {
    date::parse_stamp(value)
        .ok_or_else(|| AppError::InvalidName(t!("err-date-name", "date" => value)))
}

fn parse_calendar_stamp(value: &str) -> Result<date::Stamp, AppError> {
    let stamp = parse_stamp(value)?;
    if date::is_instant_stamp(&stamp) {
        return Err(AppError::Forbidden(t!(
            "err-link-calendar-role",
            "date" => value
        )));
    }
    Ok(stamp)
}

fn parse_instant_stamp(value: &str) -> Result<date::Stamp, AppError> {
    let stamp = parse_stamp(value)?;
    if !date::is_instant_stamp(&stamp) {
        return Err(AppError::Forbidden(t!(
            "err-link-instant-role",
            "date" => value
        )));
    }
    Ok(stamp)
}

fn calendar_order(x: &str, y: &str) -> Result<std::cmp::Ordering, AppError> {
    let x_stamp = parse_calendar_stamp(x)?;
    let y_stamp = parse_calendar_stamp(y)?;
    x_stamp.partial_cmp(&y_stamp).ok_or_else(|| {
        AppError::Forbidden(crate::i18n::t_args(
            "err-link-date-order",
            &[("x", x.to_string()), ("y", y.to_string())],
        ))
    })
}

fn validate_meeting_pair(start: &str, end: &str) -> Result<(), AppError> {
    let start_stamp = parse_instant_stamp(start)?;
    let end_stamp = parse_instant_stamp(end)?;
    let (start_at, _) = date::stamp_instant_bounds(&start_stamp)
        .ok_or_else(|| AppError::InvalidName(t!("err-date-name", "date" => start)))?;
    let (end_at, _) = date::stamp_instant_bounds(&end_stamp)
        .ok_or_else(|| AppError::InvalidName(t!("err-date-name", "date" => end)))?;
    if date::stamp_day_names(&start_stamp) != date::stamp_day_names(&end_stamp) {
        return Err(AppError::Forbidden(crate::i18n::t_args(
            "err-link-meeting-day",
            &[("x", start.to_string()), ("y", end.to_string())],
        )));
    }
    if start_at > end_at {
        return Err(AppError::Forbidden(crate::i18n::t_args(
            "err-link-meeting-order",
            &[("x", start.to_string()), ("y", end.to_string())],
        )));
    }
    Ok(())
}

fn validate_role_assignment(
    parents: &DateRoleParents,
    date_name: &str,
    role: LinkRole,
) -> Result<(), AppError> {
    parse_stamp(date_name)?;
    match role {
        LinkRole::Declared => {
            parse_calendar_stamp(date_name)?;
            if parents.declared.is_some() {
                return Err(AppError::Forbidden(t!("err-link-role-cardinality")));
            }
            if let Some((_, due)) = &parents.due
                && calendar_order(date_name, due)? == std::cmp::Ordering::Greater
            {
                return Err(AppError::Forbidden(crate::i18n::t_args(
                    "err-link-date-order",
                    &[("x", date_name.to_string()), ("y", due.clone())],
                )));
            }
        }
        LinkRole::Due => {
            parse_calendar_stamp(date_name)?;
            if parents.due.is_some() {
                return Err(AppError::Forbidden(t!("err-link-role-cardinality")));
            }
            if let Some((_, declared)) = &parents.declared
                && calendar_order(declared, date_name)? == std::cmp::Ordering::Greater
            {
                return Err(AppError::Forbidden(crate::i18n::t_args(
                    "err-link-date-order",
                    &[("x", declared.clone()), ("y", date_name.to_string())],
                )));
            }
        }
        LinkRole::Occurrence => {}
        LinkRole::Start => {
            parse_instant_stamp(date_name)?;
            if parents.start.is_some() {
                return Err(AppError::Forbidden(t!("err-link-instant-cardinality")));
            }
            if let Some((_, end)) = &parents.end {
                validate_meeting_pair(date_name, end)?;
            }
        }
        LinkRole::End => {
            parse_instant_stamp(date_name)?;
            if parents.end.is_some() {
                return Err(AppError::Forbidden(t!("err-link-instant-cardinality")));
            }
            if let Some((_, start)) = &parents.start {
                validate_meeting_pair(start, date_name)?;
            }
        }
    }
    Ok(())
}

fn validate_new_task_roles(roles: &[(String, LinkRole)]) -> Result<(), AppError> {
    let mut parents = DateRoleParents::default();
    for (date_name, role) in roles {
        validate_role_assignment(&parents, date_name, *role)?;
        let parent = Some((0, date_name.clone()));
        match role {
            LinkRole::Declared => parents.declared = parent,
            LinkRole::Due => parents.due = parent,
            LinkRole::Start => parents.start = parent,
            LinkRole::End => parents.end = parent,
            LinkRole::Occurrence => {}
        }
    }
    Ok(())
}

fn default_date_role(date_name: &str) -> Result<LinkRole, AppError> {
    let stamp = parse_stamp(date_name)?;
    Ok(if date::is_instant_stamp(&stamp) {
        LinkRole::Start
    } else {
        LinkRole::Declared
    })
}

/// A parsed selector: either a concrete node id, or a well-formed date that
/// doesn't exist in the DB yet (a "mock" date node, id 0 in the Go original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolved {
    /// ? (see source).
    Id(NodeId),
    /// ? (see source).
    MockDate(String),
}

/// Optional relations created together with a new child task.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddOptions {
    /// Exact `YYYY-MM-DD` due date.
    pub due: Option<String>,
    /// Meeting start instant; must be paired with `until`.
    pub at: Option<String>,
    /// Meeting end instant; must be paired with `at`.
    pub until: Option<String>,
    /// Reusable category under the selected date parent.
    pub category: Option<String>,
}

/// Structural preflight for a multi-link add. Temporary negative ids let us
/// validate the exact future graph before performing any store write.
struct AddPreflight {
    graph: Graph,
    next_id: NodeId,
}

impl AddPreflight {
    fn new(graph: Graph) -> Self {
        Self { graph, next_id: -1 }
    }

    fn fresh(&mut self, name: &str, date_root: bool) -> NodeId {
        let id = self.next_id;
        self.next_id -= 1;
        let node = if date_root {
            Node::new_date(id, name)
        } else {
            Node::new(id, name)
        };
        self.graph.add_node(node);
        id
    }

    fn date(&mut self, name: &str) -> Result<NodeId, AppError> {
        let existing = self
            .graph
            .nodes()
            .iter()
            .find(|(_, node)| node.name == name)
            .map(|(id, node)| (*id, node.is_date_root()));
        if let Some((id, is_date)) = existing {
            if is_date {
                return Ok(id);
            }
            return Err(AppError::InvalidName(t!(
                "err-date-name-conflict",
                "date" => name
            )));
        }
        parse_stamp(name)?;
        Ok(self.fresh(name, true))
    }

    fn link(&mut self, origin: NodeId, dest: NodeId) -> Result<(), AppError> {
        self.graph
            .link(origin, dest)
            .map_err(|error| AppError::Store(StoreError::Link(error)))
    }
}

/// Business-logic layer over a pluggable storage backend (SQLite by default).
pub struct App {
    /// Storage backend (SQLite today; other backends plug into the
    /// [`Storage`] trait).
    pub store: Box<dyn Storage>,
}

impl App {
    /// Open (or create) the SQLite database at the given path, read-write.
    pub fn open(path: &Path) -> Result<Self, AppError> {
        Ok(App {
            store: Box::new(Store::open(path)?),
        })
    }

    /// Open the store described by a resolved [`BackendConfig`].
    pub fn open_backend(cfg: &BackendConfig) -> Result<Self, AppError> {
        let mode = if cfg.readonly {
            OpenMode::ReadOnly
        } else {
            OpenMode::ReadWrite
        };
        match cfg.backend.as_str() {
            "sqlite" => Ok(App {
                store: Box::new(Store::open_with(&cfg.db, mode)?),
            }),
            "flat" => Ok(App {
                store: Box::new(FlatFileStore::open_with(&cfg.db, mode)?),
            }),
            #[cfg(any(feature = "postgres", feature = "mysql"))]
            "postgres" | "mysql" => {
                let url = cfg.db.to_string_lossy();
                crate::remote::ensure_remote_schema(&url)?;
                Ok(App {
                    store: Box::new(crate::remote::RemoteStore::connect(&url)?),
                })
            }
            other => Err(StoreError::UnsupportedBackend(other.to_string()).into()),
        }
    }

    /// Path of the database file in use.
    pub fn db_path(&self) -> &Path {
        self.store.path()
    }

    #[doc(hidden)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        Ok(App {
            store: Box::new(Store::open_in_memory()?),
        })
    }

    /// Default database location, identical to the Go original:
    /// `$XDG_CONFIG_HOME/grit/graph.db` (i.e. `~/.config/grit/graph.db`).
    /// `XDG_CONFIG_HOME` is honored explicitly when set, on every platform
    /// (upstream issue #18: on macOS the Go configdir ignores it).
    pub fn default_path() -> PathBuf {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join("grit").join("graph.db");
        }
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("grit")
            .join("graph.db")
    }

    // ----- selectors -----

    /// Resolve a selector (id / date / alias) to a node.
    pub fn resolve(&self, selector: &str) -> Result<Resolved, AppError> {
        // Positive integer -> node id.
        if let Ok(id) = selector.parse::<i64>() {
            if id > 0 {
                if selector.len() == 4
                    && date::parse_stamp(selector).is_some()
                    && self.store.get_node(id)?.is_none()
                {
                    if let Some(row) = self.store.get_node_by_name(selector)? {
                        if self.row_is_date(&row)? {
                            return Ok(Resolved::Id(row.id));
                        }
                    } else {
                        return Ok(Resolved::MockDate(selector.to_string()));
                    }
                }
                return Ok(Resolved::Id(id));
            }
            return Err(AppError::InvalidSelector(t!("err-invalid-selector")));
        }
        // Date -> existing date node, or mock d-node.
        if is_date_name(selector) {
            if let Some(row) = self.store.get_node_by_name(selector)? {
                return Ok(Resolved::Id(row.id));
            }
            return Ok(Resolved::MockDate(selector.to_string()));
        }
        // Existing flexible date roots are explicit metadata, never a global
        // widening of task-name reservation.
        if date::parse_stamp(selector).is_some()
            && let Some(row) = self.store.get_node_by_name(selector)?
            && self.row_is_date(&row)?
        {
            return Ok(Resolved::Id(row.id));
        }
        // Alias.
        if validate_node_alias(selector).is_ok() {
            if let Some(row) = self.store.get_node_by_alias(selector)? {
                return Ok(Resolved::Id(row.id));
            }
            return Ok(Resolved::Id(0)); // well-formed but not found
        }
        Err(AppError::InvalidSelector(
            t!("err-invalid-selector-detail", "sel" => selector),
        ))
    }

    fn node_kind(&self, id: NodeId) -> Result<Option<NodeKind>, AppError> {
        Ok(self
            .store
            .meta_get(&node_kind_key(id))?
            .and_then(|value| NodeKind::parse(&value)))
    }

    fn row_is_date(&self, row: &NodeRow) -> Result<bool, AppError> {
        Ok(is_date_name(&row.name) || self.node_kind(row.id)? == Some(NodeKind::Date))
    }

    fn existing_category(&self, name: &str) -> Result<Option<NodeId>, AppError> {
        match self.store.get_node_by_name(name)? {
            Some(row) if self.node_kind(row.id)? == Some(NodeKind::Category) => Ok(Some(row.id)),
            Some(_) => Err(AppError::InvalidName(t!(
                "err-category-name-conflict",
                "name" => name
            ))),
            None => Ok(None),
        }
    }

    /// Resolve a parent where a flexible stamp may name a date root to create.
    /// Ordinary tasks with stamp-like names still conflict explicitly rather
    /// than being silently reclassified as dates.
    fn resolve_date_parent(&self, selector: &str) -> Result<Resolved, AppError> {
        // A bare year is ambiguous with a numeric node id. Existing ids win;
        // otherwise a four-digit year is a date in this date-specific context.
        if selector.len() == 4
            && selector.bytes().all(|b| b.is_ascii_digit())
            && date::parse_stamp(selector).is_some()
        {
            if let Ok(id) = selector.parse::<NodeId>()
                && self.store.get_node(id)?.is_some()
            {
                return Ok(Resolved::Id(id));
            }
            if let Some(row) = self.store.get_node_by_name(selector)? {
                if self.row_is_date(&row)? {
                    return Ok(Resolved::Id(row.id));
                }
                return Err(AppError::InvalidName(t!(
                    "err-date-name-conflict",
                    "date" => selector
                )));
            }
            return Ok(Resolved::MockDate(selector.to_string()));
        }
        let resolved = self.resolve(selector)?;
        if matches!(&resolved, Resolved::Id(0)) && date::parse_stamp(selector).is_some() {
            if self.store.get_node_by_name(selector)?.is_some() {
                return Err(AppError::InvalidName(t!(
                    "err-date-name-conflict",
                    "date" => selector
                )));
            }
            return Ok(Resolved::MockDate(selector.to_string()));
        }
        Ok(resolved)
    }

    fn resolved_date_name(&self, resolved: &Resolved) -> Result<Option<String>, AppError> {
        match resolved {
            Resolved::MockDate(date) => Ok(Some(date.clone())),
            Resolved::Id(id) if *id > 0 => match self.store.get_node(*id)? {
                Some(row) if self.row_is_date(&row)? => Ok(Some(row.name)),
                _ => Ok(None),
            },
            Resolved::Id(_) => Ok(None),
        }
    }

    fn resolve_id(&self, selector: &str) -> Result<NodeId, AppError> {
        match self.resolve(selector)? {
            Resolved::Id(id) if id > 0 => Ok(id),
            Resolved::Id(_) => Err(AppError::NotFound(t!("err-node-not-found"))),
            Resolved::MockDate(_) => Err(AppError::NotFound(t!("err-node-not-found"))),
        }
    }

    fn validate_new_name(name: &str) -> Result<(), AppError> {
        validate_node_name(name).map_err(AppError::InvalidName)?;
        if is_date_name(name) {
            return Err(AppError::InvalidName(
                t!("err-reserved-name", "name" => name),
            ));
        }
        Ok(())
    }

    // ----- node operations -----

    /// Creates a root node, returns its id.
    pub fn add_root(&self, name: &str) -> Result<NodeId, AppError> {
        Self::validate_new_name(name)?;
        Ok(self.store.create_node(name, None)?)
    }

    /// Creates a root node and sets its alias (PR #32 `add -a ALIAS`).
    pub fn add_root_with_alias(&self, name: &str, alias: &str) -> Result<NodeId, AppError> {
        let id = self.add_root(name)?;
        self.set_alias(id, Some(alias))?;
        Ok(id)
    }

    /// Creates a node under `parent` and sets its alias (PR #32 `add -a`).
    pub fn add_child_with_alias(
        &self,
        name: &str,
        parent: &str,
        alias: &str,
    ) -> Result<(NodeId, NodeId), AppError> {
        let (id, pid) = self.add_child(name, parent)?;
        self.set_alias(id, Some(alias))?;
        Ok((id, pid))
    }

    /// Creates a node under the given parent selector. Returns
    /// (child id, parent id).
    pub fn add_child(&self, name: &str, parent: &str) -> Result<(NodeId, NodeId), AppError> {
        Self::validate_new_name(name)?;
        match self.resolve_date_parent(parent)? {
            Resolved::MockDate(date) => {
                let role = default_date_role(&date)?;
                let id = self.store.create_child_of_date_node(&date, name)?;
                let pid = self
                    .store
                    .get_node_by_name(&date)?
                    .map(|r| r.id)
                    .unwrap_or(0);
                // Adding under a calendar day declares the task; adding under
                // an instant starts a meeting.
                if pid > 0 {
                    self.set_link_role(pid, id, role)?;
                }
                Ok((id, pid))
            }
            Resolved::Id(0) => Err(AppError::NotFound(t!("err-parent-not-found"))),
            Resolved::Id(pid) => {
                let parent = self.store.get_node(pid)?;
                if parent.is_none() {
                    return Err(AppError::NotFound(t!("err-parent-not-found")));
                }
                let id = self.store.create_node(name, Some(pid))?;
                // Existing explicit date parent: calendar declaration or
                // meeting start, according to the stamp precision.
                if let Some(p) = parent
                    && self.row_is_date(&p)?
                {
                    let role = default_date_role(&p.name)?;
                    self.set_link_role(pid, id, role)?;
                }
                Ok((id, pid))
            }
        }
    }

    /// Create or reuse a category and attach it to a date root.
    ///
    /// Categories are reusable across dates. Their children therefore share
    /// completion state across every occurrence of that category.
    pub fn add_category(&self, date: &str, name: &str) -> Result<NodeId, AppError> {
        Self::validate_new_name(name)?;
        let resolved = self.resolve_date_parent(date)?;
        if matches!(&resolved, Resolved::Id(0)) {
            return Err(AppError::NotFound(t!("err-parent-not-found")));
        }
        if self.resolved_date_name(&resolved)?.is_none() {
            return Err(AppError::Forbidden(t!("err-category-parent-date")));
        }

        if let Some(category) = self.existing_category(name)? {
            let graph = self.full_graph()?;
            let linked = match &resolved {
                Resolved::MockDate(date) => self
                    .store
                    .get_node_by_name(date)?
                    .is_some_and(|row| graph.has_child(row.id, category)),
                Resolved::Id(id) if *id > 0 => graph.has_child(*id, category),
                Resolved::Id(_) => false,
            };
            if !linked {
                match &resolved {
                    Resolved::MockDate(date) => {
                        self.store.create_link_from_date_node(date, category)?;
                    }
                    Resolved::Id(id) if *id > 0 => self.store.create_link(*id, category)?,
                    Resolved::Id(_) => {
                        return Err(AppError::NotFound(t!("err-parent-not-found")));
                    }
                }
            }
            return Ok(category);
        }

        let category = match &resolved {
            Resolved::MockDate(date) => self.store.create_child_of_date_node(date, name)?,
            Resolved::Id(id) if *id > 0 => self.store.create_node(name, Some(*id))?,
            Resolved::Id(_) => return Err(AppError::NotFound(t!("err-parent-not-found"))),
        };
        self.store
            .meta_set(&node_kind_key(category), NodeKind::Category.as_str())?;
        Ok(category)
    }

    /// Create a child and all its optional date/category relations.
    ///
    /// A structural and semantic preflight validates the complete future graph
    /// before the first write, including anti-diamond rules and role order.
    pub fn add_child_with_options(
        &self,
        name: &str,
        parent: &str,
        options: AddOptions,
    ) -> Result<(NodeId, NodeId), AppError> {
        if options == AddOptions::default() {
            return self.add_child(name, parent);
        }
        Self::validate_new_name(name)?;

        if let Some(due) = options.due.as_deref() {
            let stamp = parse_calendar_stamp(due)?;
            if date::stamp_exact_day(&stamp).is_none() {
                return Err(AppError::InvalidName(t!("err-add-due-day", "date" => due)));
            }
        }
        match (options.at.as_deref(), options.until.as_deref()) {
            (Some(at), Some(until)) => validate_meeting_pair(at, until)?,
            (None, None) => {}
            _ => return Err(AppError::InvalidName(t!("err-add-meeting-pair"))),
        }
        if let Some(category) = options.category.as_deref() {
            Self::validate_new_name(category)?;
        }

        let resolved = self.resolve_date_parent(parent)?;
        if matches!(&resolved, Resolved::Id(0)) {
            return Err(AppError::NotFound(t!("err-parent-not-found")));
        }
        let parent_date = self.resolved_date_name(&resolved)?;
        if options.category.is_some() && parent_date.is_none() {
            return Err(AppError::Forbidden(t!("err-category-parent-date")));
        }

        let mut additional = Vec::new();
        if let Some(due) = &options.due {
            additional.push((due.clone(), LinkRole::Due));
        }
        if let Some(at) = &options.at {
            additional.push((at.clone(), LinkRole::Start));
        }
        if let Some(until) = &options.until {
            additional.push((until.clone(), LinkRole::End));
        }
        let mut roles = Vec::new();
        if options.category.is_none()
            && let Some(date_name) = &parent_date
        {
            roles.push((date_name.clone(), default_date_role(date_name)?));
        }
        roles.extend(additional.iter().cloned());
        validate_new_task_roles(&roles)?;

        let mut preflight = AddPreflight::new(self.full_graph()?);
        let parent_id = match &resolved {
            Resolved::MockDate(date) => preflight.date(date)?,
            Resolved::Id(id) if *id > 0 => *id,
            Resolved::Id(_) => return Err(AppError::NotFound(t!("err-parent-not-found"))),
        };
        let actual_parent = if let Some(category) = options.category.as_deref() {
            let category_id = match self.existing_category(category)? {
                Some(id) => id,
                None => preflight.fresh(category, false),
            };
            if !preflight.graph.has_child(parent_id, category_id) {
                preflight.link(parent_id, category_id)?;
            }
            category_id
        } else {
            parent_id
        };
        let task = preflight.fresh(name, false);
        preflight.link(actual_parent, task)?;
        for (date_name, _) in &additional {
            let date_id = preflight.date(date_name)?;
            preflight.link(date_id, task)?;
        }

        let (id, pid) = if let Some(category) = options.category.as_deref() {
            let category = self.add_category(parent, category)?;
            self.add_child(name, &category.to_string())?
        } else {
            self.add_child(name, parent)?
        };
        for (date_name, role) in additional {
            self.link_with_role(&date_name, &id.to_string(), Some(role))?;
        }
        Ok((id, pid))
    }

    fn validate_tree(spec: &TreeSpec) -> Result<(), AppError> {
        Self::validate_new_name(&spec.name)?;
        for c in &spec.children {
            Self::validate_tree(c)?;
        }
        Ok(())
    }

    /// Import a tree as a new root.
    pub fn add_root_tree(&self, spec: &TreeSpec) -> Result<NodeId, AppError> {
        Self::validate_tree(spec)?;
        Ok(self.store.create_tree(spec, None)?)
    }

    /// Import a tree as a child of the given node.
    pub fn add_child_tree(&self, spec: &TreeSpec, parent: &str) -> Result<NodeId, AppError> {
        Self::validate_tree(spec)?;
        match self.resolve_date_parent(parent)? {
            Resolved::MockDate(date) => {
                Ok(self.store.create_tree_as_child_of_date_node(&date, spec)?)
            }
            Resolved::Id(0) => Err(AppError::NotFound(t!("err-parent-not-found"))),
            Resolved::Id(pid) => {
                if self.store.get_node(pid)?.is_none() {
                    return Err(AppError::NotFound(t!("err-parent-not-found")));
                }
                Ok(self.store.create_tree(spec, Some(pid))?)
            }
        }
    }

    /// Rename a node (date nodes cannot be renamed).
    pub fn rename(&self, selector: &str, name: &str) -> Result<(), AppError> {
        if is_date_name(name) {
            return Err(AppError::Forbidden(t!("err-date-rename")));
        }
        let id = self.resolve_id(selector)?;
        Self::validate_new_name(name)?;
        if let Some(row) = self.store.get_node(id)?
            && self.row_is_date(&row)?
        {
            return Err(AppError::Forbidden(t!("err-date-rename")));
        }
        Ok(self.store.rename_node(id, name)?)
    }

    /// Returns the connected-component graph of the selected node, or a
    /// single-node mock graph for a not-yet-existing date.
    pub fn get_graph(&self, selector: &str) -> Result<Option<Graph>, AppError> {
        match self.resolve(selector)? {
            Resolved::Id(0) => Ok(None),
            Resolved::MockDate(date) => {
                let mut g = Graph::new();
                g.add_node(Node::new(0, date));
                Ok(Some(g))
            }
            Resolved::Id(id) => Ok(self.store.get_graph(id)?),
        }
    }

    /// Create a link origin -> dest (default role rule, see `link_with_role`).
    pub fn link(&self, origin: &str, dest: &str) -> Result<(), AppError> {
        self.link_with_role(origin, dest, None)
    }

    /// Create a link origin -> dest, with an optional explicit role when
    /// origin is a date (issue #62). Default rule: `due` if the target
    /// already has a `declared` date parent, else `declared`. Validates
    /// cardinality (max one `declared` + one `due` per task) and the order
    /// X ≤ Y before creating anything.
    pub fn link_with_role(
        &self,
        origin: &str,
        dest: &str,
        role: Option<LinkRole>,
    ) -> Result<(), AppError> {
        let dest_id = match self.resolve(dest)? {
            Resolved::Id(id) if id > 0 => id,
            _ => return Err(AppError::NotFound(t!("err-link-target-not-found"))),
        };
        let resolved = self.resolve_date_parent(origin)?;
        if matches!(&resolved, Resolved::Id(0)) {
            return Err(AppError::NotFound(t!("err-link-origin-not-found")));
        }
        let g = self.full_graph()?;
        let roles = self.roles_map()?;
        let parents = Self::role_date_parents(&g, &roles, dest_id);

        // Origin: id + date name when it is a date node (existing or mock).
        let (origin_id, origin_date) = match &resolved {
            Resolved::MockDate(d) => (
                self.store.get_node_by_name(d)?.map(|r| r.id),
                Some(d.clone()),
            ),
            Resolved::Id(id) => {
                let row = self.store.get_node(*id)?;
                let date_name = match row {
                    Some(row) if self.row_is_date(&row)? => Some(row.name),
                    _ => None,
                };
                (Some(*id), date_name)
            }
        };

        // Role assignment + validation (date origins only).
        let mut assigned = None;
        if let Some(odate) = &origin_date {
            let role = role.unwrap_or_else(|| {
                let stamp = date::parse_stamp(odate);
                if stamp.as_ref().is_some_and(date::is_instant_stamp) {
                    if parents.start.is_none() {
                        LinkRole::Start
                    } else {
                        LinkRole::End
                    }
                } else if parents.declared.is_some() {
                    LinkRole::Due
                } else {
                    LinkRole::Declared
                }
            });
            validate_role_assignment(&parents, odate, role)?;
            assigned = Some(role);
        }

        // Create the link (the store validates multitree / DateRooted rules).
        match &resolved {
            Resolved::MockDate(d) => self.store.create_link_from_date_node(d, dest_id)?,
            Resolved::Id(id) => self.store.create_link(*id, dest_id)?,
        }

        // Persist the role (fetch the date node id if it was just created).
        if let (Some(role), Some(odate)) = (assigned, &origin_date) {
            let oid = match origin_id {
                Some(id) => id,
                None => self
                    .store
                    .get_node_by_name(odate)?
                    .map(|r| r.id)
                    .unwrap_or(0),
            };
            if oid > 0 {
                self.set_link_role(oid, dest_id, role)?;
            }
        }
        Ok(())
    }

    /// Remove a link.
    pub fn unlink(&self, origin: &str, dest: &str) -> Result<(), AppError> {
        let origin_id = self.resolve_id(origin)?;
        let dest_id = self.resolve_id(dest)?;
        if origin_id == 0 || dest_id == 0 {
            return Err(AppError::NotFound(t!("err-link-not-found")));
        }
        self.store.delete_link(origin_id, dest_id)?;
        // issue #62 : nettoyage de la clé de rôle orpheline.
        self.clear_link_role(origin_id, dest_id)?;
        Ok(())
    }

    /// Moves a node from one parent to another: removes `origin -> node` and
    /// creates `target -> node`, atomically, with multitree validation
    /// (upstream PR #32 `move NODE ORIGIN TARGET`, issue #9). `target` may be
    /// a date (the date node is created if needed).
    pub fn move_node(&self, node: &str, origin: &str, target: &str) -> Result<(), AppError> {
        let node_id = self.resolve_id(node)?;
        let origin_id = self.resolve_id(origin)?;
        let resolved = self.resolve_date_parent(target)?;
        if matches!(&resolved, Resolved::Id(0)) {
            return Err(AppError::NotFound(t!("err-target-not-found")));
        }
        // issue #62 : le rôle suit le lien déplacé (fait avant échéance /
        // report → on déplace le lien) ; on valide l'ordre X ≤ Y avec la
        // nouvelle date avant de déplacer.
        let role = self.link_role(origin_id, node_id)?;
        if let Some(r) = role {
            let new_date: Option<String> = match &resolved {
                Resolved::MockDate(d) => Some(d.clone()),
                Resolved::Id(t) => match self.store.get_node(*t)? {
                    Some(row) if self.row_is_date(&row)? => Some(row.name),
                    _ => None,
                },
            };
            if let Some(nd) = new_date {
                let g = self.full_graph()?;
                let roles = self.roles_map()?;
                let mut others = Self::role_date_parents(&g, &roles, node_id);
                // Exclude the link being moved from cardinality checks.
                match r {
                    LinkRole::Declared => others.declared = None,
                    LinkRole::Due => others.due = None,
                    LinkRole::Start => others.start = None,
                    LinkRole::End => others.end = None,
                    LinkRole::Occurrence => {}
                }
                validate_role_assignment(&others, &nd, r)?;
            }
        }
        match &resolved {
            Resolved::MockDate(d) => {
                self.store.move_node_link(node_id, origin_id, 0, Some(d))?;
            }
            Resolved::Id(t) => {
                self.store.move_node_link(node_id, origin_id, *t, None)?;
            }
        }
        // Déplace la clé de rôle vers le nouvel origin.
        if let Some(r) = role {
            self.clear_link_role(origin_id, node_id)?;
            let new_origin = match &resolved {
                Resolved::MockDate(d) => self
                    .store
                    .get_node_by_name(d)?
                    .map(|row| row.id)
                    .unwrap_or(0),
                Resolved::Id(t) => *t,
            };
            if new_origin > 0 {
                self.set_link_role(new_origin, node_id, r)?;
            }
        }
        Ok(())
    }

    /// All nodes in the DB (upstream PR #32 `ls all`, issue #28).
    pub fn all_nodes(&self) -> Result<Vec<NodeRow>, AppError> {
        Ok(self.store.all_nodes()?)
    }

    /// The whole DB as a single graph (all nodes and links) — `dot all`.
    pub fn full_graph(&self) -> Result<Graph, AppError> {
        Ok(self.store.full_graph()?)
    }

    /// Case-insensitive name search (issue #6 search half).
    pub fn find(&self, pattern: &str) -> Result<Vec<NodeRow>, AppError> {
        Ok(self.store.find_nodes(pattern)?)
    }

    /// Set or clear a node alias.
    pub fn set_alias(&self, id: NodeId, alias: Option<&str>) -> Result<(), AppError> {
        match self.store.set_alias(id, alias) {
            Err(StoreError::AliasExists) => Err(AppError::Forbidden(t!("err-alias-exists"))),
            other => Ok(other?),
        }
    }

    /// Deletes a node; returns the orphaned children.
    pub fn remove_node(&self, selector: &str) -> Result<Vec<NodeRow>, AppError> {
        let id = self.resolve_id(selector)?;
        let orphans = self.store.delete_node(id)?;
        // issue #62 : nettoie les clés de rôle des liens supprimés (cascade).
        self.clean_orphan_roles(&[id])?;
        Ok(orphans)
    }

    /// Delete a node and its single-parent descendants.
    pub fn remove_node_recursive(&self, selector: &str) -> Result<Vec<NodeRow>, AppError> {
        let id = self.resolve_id(selector)?;
        let removed = self.store.delete_node_recursive(id)?;
        let mut ids: Vec<NodeId> = removed.iter().map(|r| r.id).collect();
        ids.push(id);
        self.clean_orphan_roles(&ids)?;
        Ok(removed)
    }

    /// Mark a node completed.
    pub fn check(&self, selector: &str) -> Result<(), AppError> {
        let id = self.resolve_id(selector)?;
        Ok(self.store.set_checked(id, true)?)
    }

    /// Mark a node uncompleted.
    pub fn uncheck(&self, selector: &str) -> Result<(), AppError> {
        let id = self.resolve_id(selector)?;
        Ok(self.store.set_checked(id, false)?)
    }

    /// Root nodes excluding date nodes, each with its id and full graph
    /// (accurate status). The id is the store root id (`row.id`), NOT a
    /// parentless node guessed inside the graph: `get_graph` is a
    /// bidirectional BFS, so a cross-linked component can contain several
    /// parentless nodes (including date nodes), and HashMap iteration order
    /// would make the choice random.
    pub fn roots_with_ids(&self) -> Result<Vec<(NodeId, Graph)>, AppError> {
        let mut out = Vec::new();
        for row in self.store.get_roots()? {
            if !self.row_is_date(&row)?
                && let Some(g) = self.store.get_graph(row.id)?
            {
                out.push((row.id, g));
            }
        }
        Ok(out)
    }

    /// Root nodes excluding date nodes, each as a full graph (accurate status).
    pub fn roots(&self) -> Result<Vec<Graph>, AppError> {
        Ok(self.roots_with_ids()?.into_iter().map(|(_, g)| g).collect())
    }

    /// All date nodes, each as a full graph.
    pub fn date_nodes(&self) -> Result<Vec<Graph>, AppError> {
        let mut out = Vec::new();
        for row in self.store.get_roots()? {
            if self.row_is_date(&row)?
                && let Some(g) = self.store.get_graph(row.id)?
            {
                out.push(g);
            }
        }
        Ok(out)
    }

    /// Names of all explicit date roots, including flexible stamps.
    /// Unlike `date_nodes`, immune to cross-links: `get_graph` is a
    /// bidirectional BFS, so a date node's graph may contain another date
    /// node reached through a multi-parent task.
    pub fn date_node_names(&self) -> Result<Vec<String>, AppError> {
        let mut names = Vec::new();
        for row in self.store.get_roots()? {
            if self.row_is_date(&row)? {
                names.push(row.name);
            }
        }
        Ok(names)
    }

    // ----- calendar support (schema v2) -----

    /// Per-date-node counters (total/open over the whole subtree) for the
    /// calendar view, restricted to the `[from, to]` date range.
    pub fn date_stats(&self, from: &str, to: &str) -> Result<Vec<DateStat>, AppError> {
        Ok(self.store.date_stats(from, to)?)
    }

    /// Per-date-node parent kinds (date root and/or undated root) in the
    /// `[from, to]` range, for coloring the calendar day cells.
    pub fn date_parent_kinds(
        &self,
        from: &str,
        to: &str,
    ) -> Result<Vec<DateParentKinds>, AppError> {
        Ok(self.store.date_parent_kinds(from, to)?)
    }

    /// Undated root nodes with subtree counters, for the agenda pane.
    pub fn undated_root_stats(&self) -> Result<Vec<UndatedRootStat>, AppError> {
        let mut out = Vec::new();
        for (id, g) in self.roots_with_ids()? {
            let desc = g.descendant_ids(id);
            let open = desc
                .iter()
                .filter(|&&d| g.get(d).map(|n| n.completed.is_none()).unwrap_or(false))
                .count() as i64;
            out.push(UndatedRootStat {
                id,
                name: g.get(id).map(|n| n.name.clone()).unwrap_or_default(),
                total: desc.len() as i64,
                open,
            });
        }
        Ok(out)
    }

    /// Read a UI metadata key (schema v2 `meta` table).
    pub fn meta_get(&self, key: &str) -> Result<Option<String>, AppError> {
        Ok(self.store.meta_get(key)?)
    }

    /// Write a UI metadata key.
    pub fn meta_set(&self, key: &str, value: &str) -> Result<(), AppError> {
        Ok(self.store.meta_set(key, value)?)
    }

    // ----- link roles & date intervals (issue #62) -----

    /// Role of the link origin -> dest, if any (route 1: `meta` table).
    pub fn link_role(&self, origin: NodeId, dest: NodeId) -> Result<Option<LinkRole>, AppError> {
        Ok(self
            .store
            .meta_get(&link_role_key(origin, dest))?
            .and_then(|v| LinkRole::parse(&v)))
    }

    fn set_link_role(&self, origin: NodeId, dest: NodeId, role: LinkRole) -> Result<(), AppError> {
        Ok(self
            .store
            .meta_set(&link_role_key(origin, dest), role.as_str())?)
    }

    fn clear_link_role(&self, origin: NodeId, dest: NodeId) -> Result<(), AppError> {
        Ok(self.store.meta_delete(&link_role_key(origin, dest))?)
    }

    /// All stored link roles, keyed by (origin, dest).
    fn roles_map(&self) -> Result<RolesMap, AppError> {
        let mut out: RolesMap = HashMap::new();
        for (k, v) in self.store.meta_all()? {
            if let Some(rest) = k.strip_prefix("link_role:")
                && let Some((o, d)) = rest.split_once(':')
                && let (Ok(o), Ok(d)) = (o.parse::<NodeId>(), d.parse::<NodeId>())
                && let Some(role) = LinkRole::parse(&v)
            {
                out.insert((o, d), role);
            }
        }
        Ok(out)
    }

    /// Direct date parents of a node, with their role when tagged (issue #62).
    pub fn date_parents_of(
        &self,
        selector: &str,
    ) -> Result<Vec<(String, Option<LinkRole>)>, AppError> {
        let id = self.resolve_id(selector)?;
        let g = self.full_graph()?;
        let roles = self.roles_map()?;
        if g.get(id).is_none() {
            return Err(AppError::NotFound(t!("err-node-not-found")));
        }
        Ok(g.parents(id)
            .iter()
            .filter_map(|p| g.get(*p).map(|pn| (pn, *p)))
            .filter(|(_, pid)| is_date_node(&g, *pid))
            .map(|(pn, pid)| (pn.name.clone(), roles.get(&(pid, id)).copied()))
            .collect())
    }

    /// Direct date parents of `id`, grouped by semantic role.
    fn role_date_parents(g: &Graph, roles: &RolesMap, id: NodeId) -> DateRoleParents {
        let mut parents = DateRoleParents::default();
        for p in g.parents(id) {
            if let Some(pn) = g.get(*p)
                && is_date_node(g, *p)
            {
                let parent = Some((*p, pn.name.clone()));
                match roles.get(&(*p, id)) {
                    Some(LinkRole::Declared) => parents.declared = parent,
                    Some(LinkRole::Due) => parents.due = parent,
                    Some(LinkRole::Start) => parents.start = parent,
                    Some(LinkRole::End) => parents.end = parent,
                    Some(LinkRole::Occurrence) | None => {}
                }
            }
        }
        parents
    }

    /// Map node -> role-tagged direct date parents (TUI extended badge).
    pub fn date_roles_map(&self) -> Result<DateRolesMap, AppError> {
        let g = self.full_graph()?;
        let roles = self.roles_map()?;
        let mut out: DateRolesMap = HashMap::new();
        for id in g.nodes().keys() {
            for p in g.parents(*id) {
                if let Some(pn) = g.get(*p)
                    && is_date_node(&g, *p)
                    && let Some(role) = roles.get(&(*p, *id))
                {
                    out.entry(*id).or_default().push((pn.name.clone(), *role));
                }
            }
        }
        Ok(out)
    }

    /// Delete role keys whose link endpoint was removed (the FK cascade
    /// removes the links silently, so the `meta` keys must be cleaned too).
    fn clean_orphan_roles(&self, ids: &[NodeId]) -> Result<(), AppError> {
        for (k, _) in self.store.meta_all()? {
            if let Some(rest) = k.strip_prefix("link_role:")
                && let Some((o, d)) = rest.split_once(':')
                && let (Ok(o), Ok(d)) = (o.parse::<NodeId>(), d.parse::<NodeId>())
                && (ids.contains(&o) || ids.contains(&d))
            {
                self.store.meta_delete(&k)?;
            }
        }
        Ok(())
    }

    /// Open tasks with both a `declared` (X) and a `due` (Y) date parent:
    /// (id, name, X, Y). Completed tasks are excluded (« en cours »).
    fn collect_intervals(&self) -> Result<Vec<(NodeId, String, String, String)>, AppError> {
        let g = self.full_graph()?;
        let roles = self.roles_map()?;
        let mut out = Vec::new();
        for (id, n) in g.nodes() {
            if n.completed.is_some() {
                continue;
            }
            let parents = Self::role_date_parents(&g, &roles, *id);
            if let (Some((_, x)), Some((_, y))) = (parents.declared, parents.due) {
                out.push((*id, n.name.clone(), x, y));
            }
        }
        Ok(out)
    }

    /// Open interval tasks appearing on intermediate days of `[from, to]`.
    /// Flexible declaration/due ranges are excluded at their bounds because
    /// `date_stats` already counts direct descendants there.
    pub fn spanning_by_day(&self, from: &str, to: &str) -> Result<Vec<DaySpanning>, AppError> {
        let (Some(from_day), Some(to_day)) = (date::parse_date(from), date::parse_date(to)) else {
            return Err(AppError::InvalidName(t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        };
        let mut by_day: BTreeMap<String, Vec<SpanningTask>> = BTreeMap::new();
        for (id, name, x, y) in self.collect_intervals()? {
            let Some(x_stamp) = date::parse_stamp(&x) else {
                continue;
            };
            let Some(y_stamp) = date::parse_stamp(&y) else {
                continue;
            };
            let Some((_, x_end)) = date::stamp_day_bounds(&x_stamp) else {
                continue;
            };
            let Some((y_start, _)) = date::stamp_day_bounds(&y_stamp) else {
                continue;
            };
            let Some(start) = x_end.checked_add(Duration::days(1)) else {
                continue;
            };
            let Some(end) = y_start.checked_sub(Duration::days(1)) else {
                continue;
            };
            let start = start.max(from_day);
            let end = end.min(to_day);
            if start > end {
                continue;
            }
            let mut day = start;
            loop {
                let key = date::format_date(&day).unwrap_or_default();
                by_day.entry(key).or_default().push(SpanningTask {
                    id,
                    name: name.clone(),
                    due: y.clone(),
                });
                if day == end {
                    break;
                }
                day += Duration::days(1);
            }
        }
        Ok(by_day
            .into_iter()
            .map(|(day, tasks)| DaySpanning { day, tasks })
            .collect())
    }

    /// Days of `[from, to]` covered by the due stamp of at least one open
    /// interval task (calendar ◆ marker, issue #62).
    pub fn due_days(&self, from: &str, to: &str) -> Result<HashSet<String>, AppError> {
        let (Some(from_day), Some(to_day)) = (date::parse_date(from), date::parse_date(to)) else {
            return Err(AppError::InvalidName(t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        };
        let mut out = HashSet::new();
        for (_, _, _, y) in self.collect_intervals()? {
            let Some(stamp) = date::parse_stamp(&y) else {
                continue;
            };
            let Some((start, end)) = date::stamp_day_bounds(&stamp) else {
                continue;
            };
            let start = start.max(from_day);
            let end = end.min(to_day);
            if start > end {
                continue;
            }
            let mut day = start;
            loop {
                out.insert(date::format_date(&day).unwrap_or_default());
                if day == end {
                    break;
                }
                day += Duration::days(1);
            }
        }
        Ok(out)
    }

    /// Meetings with a `start` and/or `end` instant, projected onto their
    /// calendar day in `[from, to]`.
    pub fn meetings_by_day(&self, from: &str, to: &str) -> Result<Vec<DayMeetings>, AppError> {
        let (Some(from_day), Some(to_day)) = (date::parse_date(from), date::parse_date(to)) else {
            return Err(AppError::InvalidName(t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        };
        let graph = self.full_graph()?;
        let roles = self.roles_map()?;
        let mut by_day: BTreeMap<String, Vec<MeetingTask>> = BTreeMap::new();
        for (id, node) in graph.nodes() {
            let parents = Self::role_date_parents(&graph, &roles, *id);
            let start = parents.start.map(|(_, name)| name);
            let end = parents.end.map(|(_, name)| name);
            if start.is_none() && end.is_none() {
                continue;
            }
            let Some(stamp_name) = start.as_ref().or(end.as_ref()) else {
                continue;
            };
            let Some(stamp) = date::parse_stamp(stamp_name) else {
                continue;
            };
            let Some((day_start, day_end)) = date::stamp_day_bounds(&stamp) else {
                continue;
            };
            let day_start = day_start.max(from_day);
            let day_end = day_end.min(to_day);
            if day_start > day_end {
                continue;
            }
            let meeting = MeetingTask {
                id: *id,
                name: node.name.clone(),
                start,
                end,
            };
            let mut day = day_start;
            loop {
                let key = date::format_date(&day).unwrap_or_default();
                by_day.entry(key).or_default().push(meeting.clone());
                if day == day_end {
                    break;
                }
                day += Duration::days(1);
            }
        }
        for meetings in by_day.values_mut() {
            meetings.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.id.cmp(&b.id)));
        }
        Ok(by_day
            .into_iter()
            .map(|(day, meetings)| DayMeetings { day, meetings })
            .collect())
    }

    // ----- import -----

    /// Parses tab/space-indented lines into trees (Go `ImportTrees`).
    pub fn import_trees(reader: impl BufRead) -> Result<Vec<TreeSpec>, AppError> {
        parse_import(reader)
    }
}

/// Parses indented lines into a list of root `TreeSpec`s. Indentation is
/// counted in leading tabs/spaces; a line becomes a child of the nearest
/// previous line with a strictly smaller indent.
pub fn parse_import(reader: impl BufRead) -> Result<Vec<TreeSpec>, AppError> {
    let mut arena: Vec<TreeSpec> = Vec::new();
    let mut parent_of: Vec<Option<usize>> = Vec::new();
    let mut root_idx: Vec<usize> = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new(); // (indent, arena index)

    for (i, line) in reader.lines().enumerate() {
        let line =
            line.map_err(|e| AppError::InvalidName(t!("err-read", "err" => e.to_string())))?;
        let indent = line.chars().take_while(|c| *c == '\t' || *c == ' ').count();
        let name = line.trim_start_matches(['\t', ' ']);
        if name.is_empty() {
            continue;
        }
        validate_node_name(name)
            .map_err(|e| AppError::InvalidName(t!("err-line", "line" => i + 1, "err" => e)))?;
        if is_date_name(name) {
            return Err(AppError::InvalidName(t!(
                "err-line-reserved",
                "line" => i + 1,
                "name" => name
            )));
        }
        while stack.last().map(|&(ind, _)| ind >= indent).unwrap_or(false) {
            stack.pop();
        }
        let idx = arena.len();
        arena.push(TreeSpec::new(name));
        parent_of.push(stack.last().map(|&(_, p)| p));
        stack.push((indent, idx));
    }

    // children always have a higher arena index than their parent
    let mut children_of: Vec<Vec<usize>> = vec![Vec::new(); arena.len()];
    for (i, parent) in parent_of.iter().enumerate() {
        match parent {
            Some(p) => children_of[*p].push(i),
            None => root_idx.push(i),
        }
    }
    fn build(idx: usize, arena: &[TreeSpec], children_of: &[Vec<usize>]) -> TreeSpec {
        TreeSpec {
            name: arena[idx].name.clone(),
            children: children_of[idx]
                .iter()
                .map(|&c| build(c, arena, children_of))
                .collect(),
        }
    }
    Ok(root_idx
        .iter()
        .map(|&i| build(i, &arena, &children_of))
        .collect())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests {
    use super::*;
    use crate::model::GritGraphExt;
    use std::io::Cursor;

    fn app() -> App {
        App::open_in_memory().unwrap()
    }

    #[test]
    fn selectors() {
        let a = app();
        let id = a.add_root("my root").unwrap();
        a.set_alias(id, Some("rooty")).unwrap();
        assert_eq!(a.resolve(&id.to_string()).unwrap(), Resolved::Id(id));
        assert_eq!(a.resolve("rooty").unwrap(), Resolved::Id(id));
        assert_eq!(
            a.resolve("2020-11-10").unwrap(),
            Resolved::MockDate("2020-11-10".into())
        );
        let d = a.add_child("today task", "2020-11-10").unwrap();
        assert_eq!(a.resolve("2020-11-10").unwrap(), Resolved::Id(d.1));
        // well-formed alias that doesn't exist resolves to id 0 (not found later)
        assert_eq!(a.resolve("nope").unwrap(), Resolved::Id(0));
        assert!(matches!(a.resolve("0"), Err(AppError::InvalidSelector(_))));
    }

    #[test]
    fn add_check_link_flow() {
        let a = app();
        let (t1, date_id) = a.add_child("Take out the trash", "2020-11-10").unwrap();
        let (groceries, _) = a.add_child("Get groceries", "2020-11-10").unwrap();
        let (bread, _) = a.add_child("Bread", &groceries.to_string()).unwrap();
        a.check(&t1.to_string()).unwrap();
        let g = a.get_graph("2020-11-10").unwrap().unwrap();
        assert_eq!(g.status(t1), crate::model::Status::Completed);
        assert_eq!(g.status(date_id), crate::model::Status::InProgress);
        // cross-link bread under a separate root (multi-parent, no diamond:
        // the two parents live under different roots)
        let proj = a.add_root("project").unwrap();
        a.link(&proj.to_string(), &bread.to_string()).unwrap();
        let g = a.get_graph(&proj.to_string()).unwrap().unwrap();
        assert_eq!(g.parents(bread).len(), 2);
        // checking proj completes its descendant bread
        a.check(&proj.to_string()).unwrap();
        let g = a.get_graph(&groceries.to_string()).unwrap().unwrap();
        assert_eq!(g.status(bread), crate::model::Status::Completed);
        assert_eq!(g.status(groceries), crate::model::Status::InProgress);
        a.uncheck(&proj.to_string()).unwrap();
        let g = a.get_graph(&groceries.to_string()).unwrap().unwrap();
        assert_eq!(g.status(bread), crate::model::Status::Inactive);
    }

    #[test]
    fn rename_guards() {
        let a = app();
        let id = a.add_root("x").unwrap();
        a.rename(&id.to_string(), "y").unwrap();
        assert!(matches!(
            a.rename(&id.to_string(), "2020-11-10"),
            Err(AppError::Forbidden(_))
        ));
        assert!(matches!(
            a.rename(&id.to_string(), ""),
            Err(AppError::InvalidName(_))
        ));
    }

    #[test]
    fn roots_and_date_nodes() {
        let a = app();
        a.add_root("project").unwrap();
        a.add_child("task", "2020-11-10").unwrap();
        let roots = a.roots().unwrap();
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].get(1).unwrap().name, "project");
        let dates = a.date_nodes().unwrap();
        assert_eq!(dates.len(), 1);
        assert_eq!(dates[0].get(2).unwrap().name, "2020-11-10");
    }

    #[test]
    fn import_parsing() {
        let input = "Book\n\tChapter 1\n\t\tRead\n\t\tExercises\n\tChapter 2\nOther\n";
        let trees = parse_import(Cursor::new(input)).unwrap();
        assert_eq!(trees.len(), 2);
        assert_eq!(trees[0].name, "Book");
        assert_eq!(trees[0].children.len(), 2);
        assert_eq!(trees[0].children[0].name, "Chapter 1");
        assert_eq!(trees[0].children[0].children.len(), 2);
        assert_eq!(trees[1].name, "Other");
        assert_eq!(trees[0].count(), 5);

        let bad = parse_import(Cursor::new("2020-11-10\n"));
        assert!(bad.is_err());
    }

    #[test]
    fn remove_node_orphans() {
        let a = app();
        let (parent, _) = a.add_child("parent", "2020-11-10").unwrap();
        let (child, _) = a.add_child("child", &parent.to_string()).unwrap();
        let orphans = a.remove_node(&parent.to_string()).unwrap();
        assert_eq!(orphans.len(), 1);
        assert_eq!(orphans[0].id, child);
        assert!(a.store.get_node(parent).unwrap().is_none());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests2 {
    use super::*;

    #[test]
    fn add_with_alias() {
        let a = App::open_in_memory().unwrap();
        let id = a.add_root_with_alias("Book", "book").unwrap();
        assert_eq!(a.resolve("book").unwrap(), Resolved::Id(id));
        let (cid, _) = a
            .add_child_with_alias("Chapter", &id.to_string(), "ch")
            .unwrap();
        assert_eq!(a.resolve("ch").unwrap(), Resolved::Id(cid));
        // duplicate alias rejected
        assert!(matches!(
            a.add_root_with_alias("Other", "book"),
            Err(AppError::Forbidden(_))
        ));
    }

    #[test]
    fn undated_root_stats_counts_subtree() {
        let a = App::open_in_memory().unwrap();
        let p = a.add_root("proj").unwrap();
        let (c, _) = a.add_child("task1", &p.to_string()).unwrap();
        let (c2, _) = a.add_child("task2", &p.to_string()).unwrap();
        a.check(&c.to_string()).unwrap();
        a.add_child("dated", "2020-11-10").unwrap();
        let stats = a.undated_root_stats().unwrap();
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].id, p);
        assert_eq!(stats[0].name, "proj");
        assert_eq!(stats[0].total, 2); // c and c2, not the root itself
        assert_eq!(stats[0].open, 1); // c2 still open
        let _ = c2;
    }

    #[test]
    fn move_node_flow() {
        let a = App::open_in_memory().unwrap();
        let (t, date_id) = a.add_child("task", "2020-11-10").unwrap();
        let proj = a.add_root("proj").unwrap();
        a.move_node(&t.to_string(), &date_id.to_string(), &proj.to_string())
            .unwrap();
        let g = a.get_graph(&proj.to_string()).unwrap().unwrap();
        assert_eq!(g.parents(t), vec![proj]);
        // date node emptied and auto-deleted
        assert!(a.store.get_node(date_id).unwrap().is_none());
        // move to another date
        a.move_node(&t.to_string(), &proj.to_string(), "2020-11-12")
            .unwrap();
        let g = a.get_graph("2020-11-12").unwrap().unwrap();
        let d = g.root_ids()[0];
        assert_eq!(g.parents(t), vec![d]);
        // moving under own descendant is a cycle -> error
        let (sub, _) = a.add_child("sub", &t.to_string()).unwrap();
        assert!(
            a.move_node(&t.to_string(), &d.to_string(), &sub.to_string())
                .is_err()
        );
    }

    #[test]
    fn all_and_find() {
        let a = App::open_in_memory().unwrap();
        a.add_root("Alpha").unwrap();
        a.add_child("beta task", "2020-11-10").unwrap();
        assert_eq!(a.all_nodes().unwrap().len(), 3); // root + date + task
        let found = a.find("TASK").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "beta task");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests_roles {
    //! issue #62 — rôles déclarée/échéance & intervalle [X, Y].
    use super::*;

    fn app_with_task() -> (App, NodeId) {
        let app = App::open_in_memory().unwrap();
        let (id, _) = app.add_child("tâche", "2026-12-29").unwrap();
        (app, id)
    }

    #[test]
    fn add_under_date_sets_declared_role() {
        let (app, id) = app_with_task();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert_eq!(
            parents,
            vec![("2026-12-29".to_string(), Some(LinkRole::Declared))]
        );
    }

    #[test]
    fn link_date_defaults_to_due_when_declared_exists() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert!(parents.contains(&("2027-01-04".to_string(), Some(LinkRole::Due))));
    }

    #[test]
    fn link_date_defaults_to_declared_without_declaration() {
        let app = App::open_in_memory().unwrap();
        let root = app.add_root("projet").unwrap();
        let (id, _) = app.add_child("tâche", &root.to_string()).unwrap();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert_eq!(
            parents,
            vec![("2027-01-04".to_string(), Some(LinkRole::Declared))]
        );
    }

    #[test]
    fn cardinality_refuses_second_declared_and_second_due() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap(); // due
        let e = app
            .link_with_role("2026-12-30", &id.to_string(), Some(LinkRole::Declared))
            .unwrap_err();
        assert!(matches!(e, AppError::Forbidden(_)));
        let e = app.link("2027-01-05", &id.to_string()).unwrap_err();
        assert!(matches!(e, AppError::Forbidden(_)));
    }

    #[test]
    fn order_refuses_due_before_declared() {
        let (app, id) = app_with_task(); // déclarée 2026-12-29
        let e = app.link("2026-12-01", &id.to_string()).unwrap_err();
        assert!(matches!(e, AppError::Forbidden(_)));
    }

    #[test]
    fn explicit_role_override() {
        let app = App::open_in_memory().unwrap();
        let root = app.add_root("projet").unwrap();
        let (id, _) = app.add_child("tâche", &root.to_string()).unwrap();
        app.link_with_role("2027-01-04", &id.to_string(), Some(LinkRole::Due))
            .unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert!(parents.contains(&("2027-01-04".to_string(), Some(LinkRole::Due))));
    }

    #[test]
    fn unlink_clears_role_and_move_moves_it() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        app.move_node(&id.to_string(), "2027-01-04", "2027-01-10")
            .unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert!(parents.contains(&("2027-01-10".to_string(), Some(LinkRole::Due))));
        assert!(!parents.iter().any(|(d, _)| d == "2027-01-04"));
        app.unlink("2027-01-10", &id.to_string()).unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert!(!parents.iter().any(|(d, _)| d == "2027-01-10"));
    }

    #[test]
    fn move_refuses_order_violation() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let e = app
            .move_node(&id.to_string(), "2027-01-04", "2026-12-01")
            .unwrap_err();
        assert!(matches!(e, AppError::Forbidden(_)));
    }

    #[test]
    fn spanning_by_day_covers_strict_intermediate_days() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let days = app.spanning_by_day("2026-12-28", "2027-01-06").unwrap();
        let days: Vec<&str> = days.iter().map(|d| d.day.as_str()).collect();
        // Bounds 2026-12-29 (declared) and 2027-01-04 (due) are excluded: the
        // task is a direct descendant there (counted by date_stats).
        assert_eq!(
            days,
            vec![
                "2026-12-30",
                "2026-12-31",
                "2027-01-01",
                "2027-01-02",
                "2027-01-03",
            ]
        );
        let one = app.spanning_by_day("2026-12-30", "2026-12-30").unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].tasks[0].id, id);
        assert_eq!(one[0].tasks[0].due, "2027-01-04");
        assert_eq!(one[0].tasks[0].name, "tâche");
        // Endpoint days emit nothing (no double-counting with date_stats).
        assert!(
            app.spanning_by_day("2026-12-29", "2026-12-29")
                .unwrap()
                .is_empty()
        );
        assert!(
            app.spanning_by_day("2027-01-04", "2027-01-04")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn spanning_excludes_completed_tasks() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        app.check(&id.to_string()).unwrap();
        assert!(
            app.spanning_by_day("2026-12-29", "2027-01-10")
                .unwrap()
                .is_empty()
        );
        assert!(app.due_days("2026-12-01", "2027-01-31").unwrap().is_empty());
    }

    #[test]
    fn spanning_handles_the_last_supported_day_without_overflow() {
        let app = App::open_in_memory().unwrap();
        let (id, _) = app.add_child("borne", "9999").unwrap();
        app.link_with_role("9999-12-31", &id.to_string(), Some(LinkRole::Due))
            .unwrap();
        let days = app.spanning_by_day("9999-01-01", "9999-12-31").unwrap();
        assert!(days.is_empty());
    }

    #[test]
    fn due_days_marks_due_date() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let dues = app.due_days("2026-12-01", "2027-01-31").unwrap();
        assert!(dues.contains("2027-01-04"));
        assert!(!dues.contains("2026-12-29"));
    }

    #[test]
    fn date_roles_map_lists_role_tagged_parents() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        let map = app.date_roles_map().unwrap();
        assert_eq!(map.get(&id).map(|v| v.len()), Some(2));
    }

    #[test]
    fn remove_node_cleans_orphan_role_keys() {
        let (app, id) = app_with_task();
        app.link("2027-01-04", &id.to_string()).unwrap();
        app.remove_node(&id.to_string()).unwrap();
        assert!(app.roles_map().unwrap().is_empty());
    }

    #[test]
    fn occurrences_allow_multiple_date_parents() {
        let (app, id) = app_with_task();
        app.link_with_role("2027-01-04", &id.to_string(), Some(LinkRole::Occurrence))
            .unwrap();
        app.link_with_role("2027-01-05", &id.to_string(), Some(LinkRole::Occurrence))
            .unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert_eq!(parents.len(), 3);
        assert_eq!(
            parents
                .iter()
                .filter(|(_, role)| *role == Some(LinkRole::Occurrence))
                .count(),
            2
        );
    }

    #[test]
    fn meeting_start_and_end_share_one_day() {
        let app = App::open_in_memory().unwrap();
        let root = app.add_root("projet").unwrap();
        let (id, _) = app.add_child("réunion", &root.to_string()).unwrap();
        app.link_with_role("2026-01-15T14:30", &id.to_string(), Some(LinkRole::Start))
            .unwrap();
        app.link_with_role("2026-01-15T15:30", &id.to_string(), Some(LinkRole::End))
            .unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert!(parents.contains(&("2026-01-15T14:30".into(), Some(LinkRole::Start))));
        assert!(parents.contains(&("2026-01-15T15:30".into(), Some(LinkRole::End))));
    }

    #[test]
    fn meeting_rejects_different_days_and_reverse_order() {
        let app = App::open_in_memory().unwrap();
        let root = app.add_root("projet").unwrap();
        let (other_day, _) = app.add_child("autre jour", &root.to_string()).unwrap();
        app.link_with_role(
            "2026-01-15T14:30",
            &other_day.to_string(),
            Some(LinkRole::Start),
        )
        .unwrap();
        assert!(
            app.link_with_role(
                "2026-01-16T15:30",
                &other_day.to_string(),
                Some(LinkRole::End),
            )
            .is_err()
        );

        let (reverse, _) = app.add_child("ordre inverse", &root.to_string()).unwrap();
        app.link_with_role(
            "2026-01-15T14:30",
            &reverse.to_string(),
            Some(LinkRole::End),
        )
        .unwrap();
        assert!(
            app.link_with_role(
                "2026-01-15T15:30",
                &reverse.to_string(),
                Some(LinkRole::Start),
            )
            .is_err()
        );
    }

    #[test]
    fn flexible_date_parents_are_explicit_and_typed() {
        let app = App::open_in_memory().unwrap();
        let (year_task, _) = app.add_child("tâche annuelle", "2026").unwrap();
        assert_eq!(
            app.date_parents_of(&year_task.to_string()).unwrap(),
            vec![("2026".into(), Some(LinkRole::Declared))]
        );
        let (meeting, _) = app.add_child("réunion", "2026-01-15T14:30").unwrap();
        assert_eq!(
            app.date_parents_of(&meeting.to_string()).unwrap(),
            vec![("2026-01-15T14:30".into(), Some(LinkRole::Start))]
        );

        let conflict = App::open_in_memory().unwrap();
        conflict.add_root("2026").unwrap();
        assert!(conflict.add_child("enfant", "2026").is_err());
        let root = conflict.add_root("root").unwrap();
        let ordinary = conflict.add_child("2026-W03", &root.to_string()).unwrap();
        assert!(
            !conflict
                .full_graph()
                .unwrap()
                .get(ordinary.0)
                .unwrap()
                .is_date_root()
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests_add_options {
    use super::*;

    fn options(
        due: Option<&str>,
        at: Option<&str>,
        until: Option<&str>,
        category: Option<&str>,
    ) -> AddOptions {
        AddOptions {
            due: due.map(str::to_string),
            at: at.map(str::to_string),
            until: until.map(str::to_string),
            category: category.map(str::to_string),
        }
    }

    #[test]
    fn add_with_due_and_meeting_options() {
        let app = App::open_in_memory().unwrap();
        let (id, _) = app
            .add_child_with_options(
                "Réunion",
                "2026-01-15",
                options(
                    Some("2026-01-16"),
                    Some("2026-01-15T14:30"),
                    Some("2026-01-15T15:30"),
                    None,
                ),
            )
            .unwrap();
        let parents = app.date_parents_of(&id.to_string()).unwrap();
        assert_eq!(parents.len(), 4);
        for expected in [
            ("2026-01-15", LinkRole::Declared),
            ("2026-01-16", LinkRole::Due),
            ("2026-01-15T14:30", LinkRole::Start),
            ("2026-01-15T15:30", LinkRole::End),
        ] {
            assert!(parents.contains(&(expected.0.into(), Some(expected.1))));
        }
    }

    #[test]
    fn category_is_reused_across_dates() {
        let app = App::open_in_memory().unwrap();
        let (first, category) = app
            .add_child_with_options(
                "Première tâche",
                "2026-07-01",
                options(None, None, None, Some("Vacances")),
            )
            .unwrap();
        let (second, same_category) = app
            .add_child_with_options(
                "Seconde tâche",
                "2026-07-02",
                options(None, None, None, Some("Vacances")),
            )
            .unwrap();
        assert_eq!(category, same_category);
        assert_ne!(first, second);
        assert_eq!(app.node_kind(category).unwrap(), Some(NodeKind::Category));
        let graph = app.full_graph().unwrap();
        assert_eq!(graph.parents(first), &[category]);
        assert_eq!(graph.parents(second), &[category]);
        assert_eq!(graph.parents(category).len(), 2);
    }

    #[test]
    fn category_due_diamond_is_rejected_before_any_write() {
        let app = App::open_in_memory().unwrap();
        app.add_child_with_options(
            "Existante",
            "2026-07-01",
            options(None, None, None, Some("Vacances")),
        )
        .unwrap();
        let before = app.all_nodes().unwrap().len();
        let result = app.add_child_with_options(
            "Diamant",
            "2026-07-01",
            options(Some("2026-07-01"), None, None, Some("Vacances")),
        );
        assert!(result.is_err());
        assert_eq!(app.all_nodes().unwrap().len(), before);
    }

    #[test]
    fn invalid_options_are_rejected_before_any_write() {
        let app = App::open_in_memory().unwrap();
        let before = app.all_nodes().unwrap().len();
        assert!(
            app.add_child_with_options(
                "Inverse",
                "2026-01-15",
                options(
                    None,
                    Some("2026-01-15T15:30"),
                    Some("2026-01-15T14:30"),
                    None,
                ),
            )
            .is_err()
        );
        assert!(
            app.add_child_with_options(
                "Due floue",
                "2026-01-15",
                options(Some("2026"), None, None, None),
            )
            .is_err()
        );
        assert!(
            app.add_child_with_options(
                "Doublon",
                "2026-01-15",
                options(Some("2026-01-15"), None, None, None),
            )
            .is_err()
        );
        assert_eq!(app.all_nodes().unwrap().len(), before);
    }

    #[test]
    fn category_requires_a_date_parent() {
        let app = App::open_in_memory().unwrap();
        let root = app.add_root("projet").unwrap();
        let before = app.all_nodes().unwrap().len();
        assert!(
            app.add_child_with_options(
                "tâche",
                &root.to_string(),
                options(None, None, None, Some("Vacances")),
            )
            .is_err()
        );
        assert_eq!(app.all_nodes().unwrap().len(), before);
    }

    #[test]
    fn meetings_are_projected_to_their_agenda_day() {
        let app = App::open_in_memory().unwrap();
        let (id, _) = app
            .add_child_with_options(
                "Planning",
                "2026-01-15",
                options(
                    None,
                    Some("2026-01-15T14:30"),
                    Some("2026-01-15T15:30"),
                    None,
                ),
            )
            .unwrap();
        let days = app.meetings_by_day("2026-01-14", "2026-01-16").unwrap();
        assert_eq!(days.len(), 1);
        assert_eq!(days[0].day, "2026-01-15");
        assert_eq!(days[0].meetings.len(), 1);
        assert_eq!(days[0].meetings[0].id, id);
        assert_eq!(
            days[0].meetings[0].start.as_deref(),
            Some("2026-01-15T14:30")
        );
        assert_eq!(days[0].meetings[0].end.as_deref(), Some("2026-01-15T15:30"));
        assert!(
            app.meetings_by_day("2026-01-16", "2026-01-16")
                .unwrap()
                .is_empty()
        );
    }
}
