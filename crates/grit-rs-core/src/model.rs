//! Multitree model — re-exported from the standalone [`mirt_core`] library
//! (MIRT: Multitree Is a Recursive Tree), with grit-rs-localized (Fluent)
//! validation and error messages kept at the app boundary.
//!
//! The local `validate_*` wrappers shadow the glob re-export on purpose: they
//! keep the localized messages defined in `locales/*.ftl`.

pub use mirt_core::model::*;

/// grit task payload with an explicit date-root marker.
///
/// mirt-core 0.18's default payload infers date roots from the node name.
/// That is too broad for grit: a task named `2026` or `2026-W03` must remain
/// an ordinary task.  Flexible date roots created by grit are instead marked
/// explicitly (and persisted through the schema-v2 `meta` table).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Node {
    /// Unique node identifier (database primary key).
    pub id: NodeId,
    /// Display name.
    pub name: String,
    /// Optional short alias.
    pub alias: Option<String>,
    /// Creation time (Unix seconds).
    pub created: i64,
    /// Completion time (Unix seconds), `None` if not completed.
    pub completed: Option<i64>,
    /// Whether `DateRooted` must keep this node parentless.
    ///
    /// Skipped in flat JSON: strict days are inferred from their name and
    /// flexible roots are restored from the persisted node-kind metadata.
    #[serde(skip)]
    pub date_root: bool,
}

impl Node {
    /// Create an ordinary node; strict `YYYY-MM-DD` names remain date roots
    /// for backward compatibility with existing graphs and flat files.
    pub fn new(id: NodeId, name: impl Into<String>) -> Self {
        let name = name.into();
        let date_root = is_date_name(&name);
        Self {
            id,
            name,
            alias: None,
            created: 0,
            completed: None,
            date_root,
        }
    }

    /// Create an explicitly marked flexible date root.
    pub fn new_date(id: NodeId, name: impl Into<String>) -> Self {
        let mut node = Self::new(id, name);
        node.date_root = true;
        node
    }

    /// Whether this payload is an explicit grit date root.
    pub fn is_date_root(&self) -> bool {
        self.date_root
    }

    /// Set the explicit date-root marker (used when loading `meta`).
    pub fn set_date_root(&mut self, value: bool) {
        self.date_root = value;
    }

    /// Whether this node is completed.
    pub fn is_completed(&self) -> bool {
        self.completed.is_some()
    }

    /// Whether this node was completed on the given day (day starts at
    /// `offset_hours`, as in mirt's standard payload).
    pub fn is_completed_on_date(
        &self,
        date: &str,
        offset_hours: i64,
    ) -> Result<bool, crate::date::DateError> {
        let Some(completed) = self.completed else {
            return Ok(false);
        };
        let Some(day) = crate::date::parse_date(date) else {
            return Ok(false);
        };
        let (start, end) = crate::date::day_bounds(&day, offset_hours)?;
        Ok(completed >= start && completed < end)
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl mirt_core::model::NodeData for Node {
    fn id(&self) -> NodeId {
        self.id
    }

    fn set_id(&mut self, id: NodeId) {
        self.id = id;
    }

    fn is_date_node(&self) -> bool {
        self.date_root
    }

    fn label_hash<H: std::hash::Hasher>(&self, state: &mut H) {
        use std::hash::Hash;
        self.name.hash(state);
        self.alias.hash(state);
    }
}

/// Explicit node kind persisted in the schema-v2 `meta` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// A strict day or flexible `Stamp` root.
    Date,
    /// A reusable category between date roots and tasks.
    Category,
}

impl NodeKind {
    /// Stable metadata value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Category => "category",
        }
    }

    /// Parse a stable metadata value.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "date" => Some(Self::Date),
            "category" => Some(Self::Category),
            _ => None,
        }
    }
}

/// `meta` key carrying a node's explicit kind.
pub fn node_kind_key(id: NodeId) -> String {
    format!("node_kind:{id}")
}

/// Strict `YYYY-MM-DD` calendar-date check used by grit's domain rules.
///
/// mirt-core 0.18 widens its own `is_date_name` to years, ISO weeks,
/// instants and deep-time stamps for semantic zoom. grit's stored tasks and
/// SQLite queries still use day precision: keeping this local wrapper prevents
/// a task named `2026` from being treated as a date root or auto-deleted when
/// its last child is removed. The widened predicate remains available as
/// `mirt_core::model::is_date_name` for callers that explicitly want it.
pub fn is_date_name(name: &str) -> bool {
    let b = name.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: &[u8]| r.iter().all(|c| c.is_ascii_digit());
    if !digits(&b[0..4]) || !digits(&b[5..7]) || !digits(&b[8..10]) {
        return false;
    }
    let number = |r: &[u8]| r.iter().fold(0u32, |acc, c| acc * 10 + u32::from(c - b'0'));
    let year = number(&b[0..4]);
    let month = number(&b[5..7]);
    let day = number(&b[8..10]);
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    day <= days_in_month
}

/// grit-rs graph type: a multitree with the **date-rooted** rule (a date node
/// can never become a child). Since mirt-core 0.5, that rule is opt-in via the
/// [`mirt_core::DateRooted`] combinator, so we shadow the glob re-export with
/// this concrete alias — like the local `validate_*` wrappers below.
pub type Graph = mirt_core::Graph<mirt_core::DateRooted<mirt_core::Multitree>, Node>;

/// Whether `id` is a grit date root: an explicit date payload **and** no parent.
pub fn is_date_node(g: &Graph, id: NodeId) -> bool {
    g.get(id).is_some_and(Node::is_date_root) && g.parents(id).is_empty()
}

/// Task-specific graph operations that mirt implements only for its standard
/// payload. grit's explicit-date payload provides the same semantics here.
pub trait GritGraphExt {
    /// Completion status of a node and its descendants.
    fn status(&self, id: NodeId) -> Status;
    /// Propagate completion upwards and return the changed payloads.
    fn backprop(&mut self, start: NodeId) -> Vec<(NodeId, Option<i64>)>;
    /// Sort every child list by natural name.
    fn sort_children_by_name(&mut self);
    /// Sort every child list with the requested mode.
    fn sort_children(&mut self, mode: mirt_core::sort::SortMode);
}

impl GritGraphExt for Graph {
    fn status(&self, id: NodeId) -> Status {
        let Some(node) = self.get(id) else {
            return Status::Inactive;
        };
        if node.is_completed() {
            return Status::Completed;
        }
        if self
            .descendant_ids(id)
            .iter()
            .any(|&child| self.get(child).is_some_and(Node::is_completed))
        {
            return Status::InProgress;
        }
        Status::Inactive
    }

    #[allow(deprecated)] // payload-only completion edit, as in mirt's backprop
    fn backprop(&mut self, start: NodeId) -> Vec<(NodeId, Option<i64>)> {
        use std::collections::{HashMap, HashSet, VecDeque};

        if self.get(start).is_none() {
            return Vec::new();
        }
        let mut ancestors: HashSet<NodeId> = HashSet::from([start]);
        ancestors.extend(self.ancestor_ids(start));
        let mut child_count: HashMap<NodeId, usize> = HashMap::new();
        for &id in &ancestors {
            if self.get(id).is_none() {
                continue;
            }
            child_count.insert(
                id,
                self.children(id)
                    .iter()
                    .filter(|child| ancestors.contains(child))
                    .count(),
            );
        }
        let mut queue: VecDeque<NodeId> = child_count
            .iter()
            .filter(|(_, count)| **count == 0)
            .map(|(id, _)| *id)
            .collect();
        let mut order = Vec::new();
        let mut done = HashSet::new();
        while let Some(id) = queue.pop_front() {
            if !done.insert(id) {
                continue;
            }
            order.push(id);
            for &parent in self.parents(id) {
                if let Some(count) = child_count.get_mut(&parent) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        queue.push_back(parent);
                    }
                }
            }
        }

        let mut updates = Vec::new();
        for id in order {
            let Some(node) = self.get(id) else {
                continue;
            };
            let completed = node.completed;
            let children = self.children(id).to_vec();
            if children.is_empty() {
                continue;
            }
            let all_done = children
                .iter()
                .all(|child| self.get(*child).is_some_and(Node::is_completed));
            if completed.is_some() != all_done {
                let new_value = if all_done {
                    children
                        .first()
                        .and_then(|child| self.get(*child))
                        .and_then(|node| node.completed)
                } else {
                    None
                };
                updates.push((id, new_value));
                if let Some(node) = self.get_mut(id) {
                    node.completed = new_value;
                }
            }
        }
        updates
    }

    fn sort_children_by_name(&mut self) {
        self.sort_children(mirt_core::sort::SortMode::Name);
    }

    fn sort_children(&mut self, mode: mirt_core::sort::SortMode) {
        use mirt_core::sort::SortMode;
        use std::collections::HashMap;

        let names: HashMap<NodeId, String> = self
            .nodes()
            .iter()
            .map(|(id, node)| (*id, node.name.clone()))
            .collect();
        let ranks: HashMap<NodeId, u8> = self
            .nodes()
            .keys()
            .map(|&id| {
                let rank = match self.status(id) {
                    Status::Inactive => 0,
                    Status::InProgress => 1,
                    Status::Completed => 2,
                    _ => 0,
                };
                (id, rank)
            })
            .collect();
        let mut out = Graph::new();
        for id in self.all_ids() {
            if let Some(node) = self.get(id) {
                out.add_node(node.clone());
            }
        }
        for origin in self.all_ids() {
            let mut children = self.children(origin).to_vec();
            match mode {
                SortMode::Name => children.sort_by(|a, b| {
                    let a = names.get(a).map(String::as_str).unwrap_or("");
                    let b = names.get(b).map(String::as_str).unwrap_or("");
                    mirt_core::sort::natural_cmp(a, b)
                }),
                SortMode::Id => children.sort_unstable(),
                SortMode::Status => {
                    children.sort_by_key(|child| ranks.get(child).copied().unwrap_or(0));
                }
                _ => {}
            }
            for child in children {
                if out.link(origin, child).is_err() {
                    return; // keep the original graph on invalid legacy input
                }
            }
        }
        *self = out;
    }
}

/// Rebuild a graph with nodes and links in ascending id order.
///
/// mirt-core 0.18 stores adjacency in `Graph` rather than in each `Node`.
/// Rebuilding through the validated link API gives us deterministic parent and
/// child ordering without relying on the removed payload fields.
pub(crate) fn sort_graph_by_id(g: &Graph) -> Result<Graph, LinkError> {
    let mut out = Graph::new();
    for id in g.all_ids() {
        if let Some(n) = g.get(id) {
            out.add_node(n.clone());
        }
    }
    let mut links = Vec::new();
    for id in g.all_ids() {
        for &child in g.children(id) {
            links.push((id, child));
        }
    }
    links.sort_unstable();
    for (origin, dest) in links {
        out.link(origin, dest)?;
    }
    Ok(out)
}

/// Merge the missing nodes and links of `src` into `dst`.
///
/// Since mirt-core 0.18, cloning a payload no longer clones its adjacency.
/// This helper makes that explicit for component merges (store imports and
/// the TUI's undated-root view), while preserving existing destination nodes.
pub fn merge_graph(dst: &mut Graph, src: &Graph) -> Result<(), LinkError> {
    for id in src.all_ids() {
        if dst.get(id).is_none()
            && let Some(n) = src.get(id)
        {
            dst.add_node(n.clone());
        }
    }
    for origin in src.all_ids() {
        for &dest in src.children(origin) {
            if !dst.has_child(origin, dest) {
                dst.link(origin, dest)?;
            }
        }
    }
    Ok(())
}

/// Localized message for a [`LinkError`] (Fluent keys `err-link-*`).
pub fn link_error_message(e: &LinkError) -> String {
    match e {
        LinkError::AlreadyExists => crate::i18n::t("err-link-exists"),
        LinkError::Cycle => crate::i18n::t("err-link-cycle"),
        LinkError::Diamond => crate::i18n::t("err-link-diamond"),
        LinkError::CannotUnrootDateNode => crate::i18n::t("err-link-unroot-date"),
        LinkError::SelfLoop => crate::i18n::t("err-link-self"),
        LinkError::NotFound => crate::i18n::t("err-link-not-found"),
        LinkError::NodeNotFound(id) => {
            crate::i18n::t_args("err-node-not-found-id", &[("id", id.to_string())])
        }
        // `LinkError` is `#[non_exhaustive]` in mirt-core 0.6: future variants
        // fall back to a generic localized message.
        _ => crate::i18n::t("err-link-unknown"),
    }
}

/// Validate a `YYYY-MM-DD` date name (localized errors).
pub fn validate_date_node_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(crate::t!("err-date-name-empty"));
    }
    if !is_date_name(name) {
        return Err(crate::t!("err-date-name", "date" => name));
    }
    Ok(())
}

/// Node names: non-empty, at most 100 bytes (as in Go's `len`), not a date.
pub fn validate_node_name(name: &str) -> Result<(), String> {
    if is_date_name(name) {
        return Err(crate::t!("err-name-reserved"));
    }
    if name.is_empty() {
        return Err(crate::t!("err-name-empty"));
    }
    if name.len() > 100 {
        return Err(crate::t!("err-name-too-long"));
    }
    Ok(())
}

/// Validate an alias (localized errors).
pub fn validate_node_alias(alias: &str) -> Result<(), String> {
    if alias.is_empty() {
        return Err(crate::t!("err-alias-empty"));
    }
    if alias.len() > 100 {
        return Err(crate::t!("err-alias-too-long"));
    }
    Ok(())
}

/// Role of a link between a date root and a task.
///
/// `Declared`/`Due` retain the interval semantics of issue #62. `Occurrence`
/// allows any number of additional dates. `Start`/`End` are sub-day instants
/// forming a meeting on one calendar day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkRole {
    /// The date the task was declared on (`add -p <date>`).
    Declared,
    /// The due date of the task (`link <date> <task>` by default).
    Due,
    /// An additional occurrence; cardinality is intentionally unbounded.
    Occurrence,
    /// Start instant of a meeting.
    Start,
    /// End instant of a meeting.
    End,
}

impl LinkRole {
    /// Stable string stored in the `meta` table.
    pub fn as_str(&self) -> &'static str {
        match self {
            LinkRole::Declared => "declared",
            LinkRole::Due => "due",
            LinkRole::Occurrence => "occurrence",
            LinkRole::Start => "start",
            LinkRole::End => "end",
        }
    }

    /// Parse a stored / CLI role string.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "declared" => Some(LinkRole::Declared),
            "due" => Some(LinkRole::Due),
            "occurrence" => Some(LinkRole::Occurrence),
            "start" => Some(LinkRole::Start),
            "end" => Some(LinkRole::End),
            _ => None,
        }
    }

    /// Locale key of the human label (« déclarée » / « échéance »).
    pub fn label_key(&self) -> &'static str {
        match self {
            LinkRole::Declared => "role-declared",
            LinkRole::Due => "role-due",
            LinkRole::Occurrence => "role-occurrence",
            LinkRole::Start => "role-start",
            LinkRole::End => "role-end",
        }
    }
}

/// `meta` key carrying the role of the link origin -> dest (issue #62,
/// route 1: roles live in the schema v2 `meta` table, no migration).
pub fn link_role_key(origin: NodeId, dest: NodeId) -> String {
    format!("link_role:{origin}:{dest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grit_date_names_keep_day_precision() {
        assert!(is_date_name("2026-02-28"));
        assert!(is_date_name("2024-02-29"));
        assert!(!is_date_name("2023-02-29"));
        assert!(!is_date_name("2026"));
        assert!(!is_date_name("2026-W03"));
        assert!(!is_date_name("2026-01-15T14:30"));
        assert!(!is_date_name("65 Ma"));
        // These names remain valid task names in grit, despite mirt's
        // wider semantic-zoom predicate.
        assert!(validate_node_name("2026").is_ok());
        assert!(validate_node_name("2026-W03").is_ok());
    }
}
