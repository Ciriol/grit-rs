//! In-memory multitree: nodes, directed links, validation and status
//! propagation. Mirrors the `multitree` package of the Go original.

use std::collections::{HashMap, HashSet, VecDeque};

use chrono::{Duration, Local, NaiveDate, TimeZone};

/// Node identifier (database primary key).
pub type NodeId = i64;

/// Number of hours the "day" of a date node starts after midnight.
/// Kept identical to the Go original (4 A.M.), used for the `[*]` marker.
pub const DAY_START_OFFSET_HOURS: i64 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
/// A task node of the multitree.
pub struct Node {
    /// ? (see source).
    pub id: NodeId,
    /// ? (see source).
    pub name: String,
    /// ? (see source).
    pub alias: Option<String>,
    /// ? (see source).
    pub created: i64,
    /// ? (see source).
    pub completed: Option<i64>,
    /// ? (see source).
    pub parents: Vec<NodeId>,
    /// ? (see source).
    pub children: Vec<NodeId>,
}

impl Node {
    /// Create the TUI state for a view.
    pub fn new(id: NodeId, name: impl Into<String>) -> Self {
        Node {
            id,
            name: name.into(),
            alias: None,
            created: 0,
            completed: None,
            parents: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Whether the node is completed.
    pub fn is_completed(&self) -> bool {
        self.completed.is_some()
    }

    /// Whether the node has no parent.
    pub fn is_root(&self) -> bool {
        self.parents.is_empty()
    }

    /// Whether the node has no child.
    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    /// Whether the node is a date node (`YYYY-MM-DD` root).
    pub fn is_date_node(&self) -> bool {
        self.is_root() && is_date_name(&self.name)
    }

    /// True if the node was completed on the given `YYYY-MM-DD` date, where
    /// the day starts at `DAY_START_OFFSET_HOURS` A.M. local time.
    pub fn is_completed_on_date(&self, date: &str, offset_hours: i64) -> bool {
        let Some(completed) = self.completed else {
            return false;
        };
        let Ok(day) = NaiveDate::parse_from_str(date, "%Y-%m-%d") else {
            return false;
        };
        let Some(start) = Local
            .from_local_datetime(&day.and_hms_opt(0, 0, 0).expect("midnight is a valid time"))
            .single()
        else {
            return false;
        };
        let start = start + Duration::hours(offset_hours);
        let end = start + Duration::hours(24);
        let t = Local.timestamp_opt(completed, 0).single();
        match t {
            Some(t) => t >= start && t < end,
            None => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Node completion status.
pub enum Status {
    /// All descendants completed.
    Completed,
    /// Some descendants completed.
    InProgress,
    /// No descendant completed.
    Inactive,
}

impl Status {
    /// as_str (see source).
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Completed => "completed",
            Status::InProgress => "in progress",
            Status::Inactive => "inactive",
        }
    }

    /// Render the status checkbox.
    pub fn checkbox(&self) -> &'static str {
        match self {
            Status::Completed => "[x]",
            Status::InProgress => "[~]",
            Status::Inactive => "[ ]",
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
/// Link validation error.
pub enum LinkError {
    #[error("{}", crate::i18n::t("err-link-exists"))]
    /// Link already exists.
    AlreadyExists,
    #[error("{}", crate::i18n::t("err-link-cycle"))]
    /// The link would create a cycle.
    Cycle,
    #[error("{}", crate::i18n::t("err-link-diamond"))]
    /// The link would create a diamond (two paths).
    Diamond,
    #[error("{}", crate::i18n::t("err-link-unroot-date"))]
    /// A date node cannot lose its root status.
    CannotUnrootDateNode,
    #[error("{}", crate::i18n::t("err-link-self"))]
    /// Self-link.
    SelfLoop,
    #[error("{}", crate::i18n::t("err-link-not-found"))]
    /// Selector or node not found.
    NotFound,
    #[error("{}", crate::i18n::t_args("err-node-not-found-id", &[("id", .0.to_string())]))]
    /// ? (see source).
    NodeNotFound(NodeId),
}

/// A multitree: a DAG of nodes with directed parent -> child links.
/// Multiple parents are allowed (cross links), cycles and diamonds are not.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    /// ? (see source).
    pub nodes: HashMap<NodeId, Node>,
}

impl Graph {
    /// Create the TUI state for a view.
    pub fn new() -> Self {
        Graph::default()
    }

    /// add_node (see source).
    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.id, node);
    }

    /// Get a node by id.
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// Get a mutable node by id.
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(&id)
    }

    /// Whether `origin -> child` link exists.
    pub fn has_child(&self, origin: NodeId, dest: NodeId) -> bool {
        self.get(origin)
            .map(|n| n.children.contains(&dest))
            .unwrap_or(false)
    }

    /// All node ids, sorted by id ascending.
    pub fn all_ids(&self) -> Vec<NodeId> {
        let mut ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// Root node ids (no parents), sorted by id ascending.
    pub fn root_ids(&self) -> Vec<NodeId> {
        let mut roots: Vec<NodeId> = self
            .nodes
            .values()
            .filter(|n| n.is_root())
            .map(|n| n.id)
            .collect();
        roots.sort_unstable();
        roots
    }

    /// Flat list of descendants (excluding the node itself), deduplicated and
    /// sorted by id.
    pub fn descendant_ids(&self, id: NodeId) -> Vec<NodeId> {
        let mut seen = HashSet::from([id]);
        let mut out = Vec::new();
        let mut queue = VecDeque::from([id]);
        while let Some(cur) = queue.pop_front() {
            if let Some(n) = self.get(cur) {
                for &c in &n.children {
                    if seen.insert(c) {
                        out.push(c);
                        queue.push_back(c);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// Flat list of ancestors (excluding the node itself), deduplicated and
    /// sorted by id.
    pub fn ancestor_ids(&self, id: NodeId) -> Vec<NodeId> {
        let mut seen = HashSet::from([id]);
        let mut out = Vec::new();
        let mut queue = VecDeque::from([id]);
        while let Some(cur) = queue.pop_front() {
            if let Some(n) = self.get(cur) {
                for &p in &n.parents {
                    if seen.insert(p) {
                        out.push(p);
                        queue.push_back(p);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// Leaf descendants (excluding the node itself), sorted by id.
    pub fn leaf_ids(&self, id: NodeId) -> Vec<NodeId> {
        self.descendant_ids(id)
            .into_iter()
            .filter(|&d| self.get(d).map(|n| n.is_leaf()).unwrap_or(false))
            .collect()
    }

    /// status (see source).
    pub fn status(&self, id: NodeId) -> Status {
        let Some(n) = self.get(id) else {
            return Status::Inactive;
        };
        if n.is_completed() {
            return Status::Completed;
        }
        if self
            .descendant_ids(id)
            .iter()
            .any(|&d| self.get(d).map(|x| x.is_completed()).unwrap_or(false))
        {
            return Status::InProgress;
        }
        Status::Inactive
    }

    /// Checks whether adding `origin -> dest` keeps the graph a valid
    /// multitree (no cycle, no diamond, dest is not a date node, link does
    /// not already exist).
    pub fn validate_new_link(&self, origin: NodeId, dest: NodeId) -> Result<(), LinkError> {
        if !self.nodes.contains_key(&origin) || !self.nodes.contains_key(&dest) {
            return Err(LinkError::NodeNotFound(
                if !self.nodes.contains_key(&origin) {
                    origin
                } else {
                    dest
                },
            ));
        }
        if origin == dest {
            return Err(LinkError::SelfLoop);
        }
        if self.has_child(origin, dest) {
            return Err(LinkError::AlreadyExists);
        }
        if is_date_name(&self.nodes[&dest].name) {
            return Err(LinkError::CannotUnrootDateNode);
        }

        // Tentatively add the edge and run the global checks.
        let mut g = self.clone();
        g.nodes
            .get_mut(&origin)
            .expect("origin in graph")
            .children
            .push(dest);
        g.nodes
            .get_mut(&dest)
            .expect("dest in graph")
            .parents
            .push(origin);
        if g.has_back_edge() {
            return Err(LinkError::Cycle);
        }
        if g.has_diamond() {
            return Err(LinkError::Diamond);
        }
        Ok(())
    }

    /// Creates a directed link origin -> dest if the graph stays valid.
    pub fn link(&mut self, origin: NodeId, dest: NodeId) -> Result<(), LinkError> {
        self.validate_new_link(origin, dest)?;
        self.nodes
            .get_mut(&origin)
            .expect("origin in graph")
            .children
            .push(dest);
        self.nodes
            .get_mut(&dest)
            .expect("dest in graph")
            .parents
            .push(origin);
        Ok(())
    }

    /// Removes an existing directed link.
    pub fn unlink(&mut self, origin: NodeId, dest: NodeId) -> Result<(), LinkError> {
        if !self.has_child(origin, dest) {
            return Err(LinkError::NotFound);
        }
        let o = self.nodes.get_mut(&origin).expect("origin in graph");
        o.children.retain(|&c| c != dest);
        let d = self.nodes.get_mut(&dest).expect("dest in graph");
        d.parents.retain(|&p| p != origin);
        Ok(())
    }

    /// True if the directed graph contains a back edge (a cycle). Each root
    /// gets a fresh DFS state, as in the Go original.
    pub fn has_back_edge(&self) -> bool {
        let mut roots = self.root_ids();
        if roots.is_empty() && !self.nodes.is_empty() {
            // Cyclic graph: start from any node.
            roots.push(*self.nodes.keys().next().expect("non-empty graph"));
        }
        for r in roots {
            let mut state: HashMap<NodeId, u8> = HashMap::new();
            let mut stack: Vec<(NodeId, usize)> = vec![(r, 0)];
            state.insert(r, 1);
            while let Some((cur, idx)) = stack.pop() {
                let children = self.nodes[&cur].children.clone();
                if idx < children.len() {
                    stack.push((cur, idx + 1));
                    let nxt = children[idx];
                    match state.get(&nxt).copied().unwrap_or(0) {
                        1 => return true,
                        0 => {
                            state.insert(nxt, 1);
                            stack.push((nxt, 0));
                        }
                        _ => {}
                    }
                } else {
                    state.insert(cur, 2);
                }
            }
        }
        false
    }

    /// True if the DAG contains a diamond (a node reachable by two directed
    /// paths from a common ancestor, detected as a black node revisited
    /// within a single root's DFS).
    pub fn has_diamond(&self) -> bool {
        for r in self.root_ids() {
            let mut state: HashMap<NodeId, u8> = HashMap::new();
            let mut stack: Vec<(NodeId, usize)> = vec![(r, 0)];
            state.insert(r, 1);
            while let Some((cur, idx)) = stack.pop() {
                let children = self.nodes[&cur].children.clone();
                if idx < children.len() {
                    stack.push((cur, idx + 1));
                    let nxt = children[idx];
                    match state.get(&nxt).copied().unwrap_or(0) {
                        2 => return true,
                        1 => {}
                        _ => {
                            state.insert(nxt, 1);
                            stack.push((nxt, 0));
                        }
                    }
                } else {
                    state.insert(cur, 2);
                }
            }
        }
        false
    }

    /// Propagates completion status upward from `start`'s ancestors, exactly
    /// like the Go `backpropCompletion`: a node with at least one child is
    /// completed iff ALL its children are completed (taking the first
    /// child's completion time); otherwise it is not completed. Returns the
    /// list of (node id, new completed value) updates and applies them to
    /// the in-memory graph.
    pub fn backprop(&mut self, start: NodeId) -> Vec<(NodeId, Option<i64>)> {
        let mut ancestors: HashSet<NodeId> = HashSet::from([start]);
        ancestors.extend(self.ancestor_ids(start));

        // Kahn leaves-first over the ancestor subgraph: a node is ready once
        // all its children that are themselves ancestors have been processed.
        let mut child_count: HashMap<NodeId, usize> = HashMap::new();
        for &a in &ancestors {
            let n = &self.nodes[&a];
            child_count.insert(
                a,
                n.children.iter().filter(|c| ancestors.contains(c)).count(),
            );
        }
        let mut queue: VecDeque<NodeId> = child_count
            .iter()
            .filter(|(_, c)| **c == 0)
            .map(|(id, _)| *id)
            .collect();
        let mut order: Vec<NodeId> = Vec::new();
        while let Some(n) = queue.pop_front() {
            order.push(n);
            if let Some(node) = self.get(n) {
                for &p in &node.parents {
                    if let Some(c) = child_count.get_mut(&p) {
                        *c -= 1;
                        if *c == 0 {
                            queue.push_back(p);
                        }
                    }
                }
            }
        }

        let mut updates = Vec::new();
        for n in order {
            let node = &self.nodes[&n];
            if node.children.is_empty() {
                continue; // leaves keep their own completion value
            }
            let all_done = node
                .children
                .iter()
                .all(|c| self.nodes[c].completed.is_some());
            if node.completed.is_some() != all_done {
                let new_val = if all_done {
                    self.nodes[&node.children[0]].completed
                } else {
                    None
                };
                updates.push((n, new_val));
                self.nodes.get_mut(&n).expect("node in graph").completed = new_val;
            }
        }
        updates
    }

    /// Sorts every node's children by natural name order (like the Go CLI's
    /// `SortNodesByName` applied before rendering).
    pub fn sort_children_by_name(&mut self) {
        self.sort_children(crate::text::SortMode::Name);
    }

    /// Sorts every node's children according to the given sort mode.
    pub fn sort_children(&mut self, mode: crate::text::SortMode) {
        use crate::text::SortMode;
        let names: HashMap<NodeId, String> = self
            .nodes
            .iter()
            .map(|(k, v)| (*k, v.name.clone()))
            .collect();
        let ranks: HashMap<NodeId, u8> = self
            .nodes
            .keys()
            .map(|&id| {
                let r = match self.status(id) {
                    Status::Inactive => 0,
                    Status::InProgress => 1,
                    Status::Completed => 2,
                };
                (id, r)
            })
            .collect();
        for n in self.nodes.values_mut() {
            match mode {
                SortMode::Name => n
                    .children
                    .sort_by(|a, b| crate::text::natural_cmp(&names[a], &names[b])),
                SortMode::Id => n.children.sort_unstable(),
                SortMode::Status => n.children.sort_by_key(|c| ranks[c]),
            }
        }
    }
}

/// Strict `YYYY-MM-DD` calendar date check (date node names).
pub fn is_date_name(name: &str) -> bool {
    if name.len() != 10 {
        return false;
    }
    NaiveDate::parse_from_str(name, "%Y-%m-%d").is_ok()
}

/// Validate a `YYYY-MM-DD` date name.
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

/// Validate an alias.
pub fn validate_node_alias(alias: &str) -> Result<(), String> {
    if alias.is_empty() {
        return Err(crate::t!("err-alias-empty"));
    }
    if alias.len() > 100 {
        return Err(crate::t!("err-alias-too-long"));
    }
    Ok(())
}

/// Today's date as `YYYY-MM-DD` in local time.
pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

/// A tree parsed from indented text lines (for `import`), before insertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeSpec {
    /// ? (see source).
    pub name: String,
    /// ? (see source).
    pub children: Vec<TreeSpec>,
}

impl TreeSpec {
    /// Create the TUI state for a view.
    pub fn new(name: impl Into<String>) -> Self {
        TreeSpec {
            name: name.into(),
            children: Vec::new(),
        }
    }

    /// count (see source).
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(|c| c.count()).sum::<usize>()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn node(id: NodeId, name: &str) -> Node {
        Node::new(id, name)
    }

    fn graph_with(links: &[(NodeId, NodeId)], names: &[(NodeId, &str)]) -> Graph {
        let mut g = Graph::new();
        for (id, name) in names {
            g.add_node(node(*id, name));
        }
        for &(o, d) in links {
            g.link(o, d).unwrap();
        }
        g
    }

    #[test]
    fn date_names() {
        assert!(is_date_name("2020-11-10"));
        assert!(!is_date_name("2020-13-10"));
        assert!(!is_date_name("2020-11-31"));
        assert!(!is_date_name("2020-1-1"));
        assert!(!is_date_name("hello"));
        assert!(!is_date_name(""));
        assert_eq!(
            validate_node_name("2020-11-10"),
            Err(crate::t!("err-name-reserved"))
        );
        assert!(validate_node_name("ok").is_ok());
        assert!(validate_node_name("").is_err());
        assert!(validate_node_name(&"x".repeat(101)).is_err());
        assert!(validate_node_name(&"x".repeat(100)).is_ok());
    }

    #[test]
    fn link_basic_and_duplicate() {
        let mut g = graph_with(&[], &[(1, "a"), (2, "b")]);
        assert!(g.link(1, 2).is_ok());
        assert_eq!(g.link(1, 2), Err(LinkError::AlreadyExists));
        assert_eq!(g.link(2, 2), Err(LinkError::SelfLoop));
        assert_eq!(g.link(1, 3), Err(LinkError::NodeNotFound(3)));
    }

    #[test]
    fn link_cycle_rejected() {
        let mut g = graph_with(&[], &[(1, "a"), (2, "b")]);
        g.link(1, 2).unwrap();
        assert_eq!(g.link(2, 1), Err(LinkError::Cycle));
        let mut g2 = graph_with(&[], &[(1, "a"), (2, "b"), (3, "c")]);
        g2.link(1, 2).unwrap();
        g2.link(2, 3).unwrap();
        assert_eq!(g2.link(3, 1), Err(LinkError::Cycle));
    }

    #[test]
    fn diamond_rejected_but_cross_links_ok() {
        // 1->2, 1->3, then 2->4 and 3->4 would be a diamond
        let mut g = graph_with(&[], &[(1, "r"), (2, "a"), (3, "b"), (4, "x")]);
        g.link(1, 2).unwrap();
        g.link(1, 3).unwrap();
        g.link(2, 4).unwrap();
        assert_eq!(g.link(3, 4), Err(LinkError::Diamond));
        // cross link from an unrelated root is fine (multi-parent)
        g.add_node(node(5, "other"));
        assert!(g.link(5, 4).is_ok());
        assert_eq!(g.get(4).unwrap().parents, vec![2, 5]);
    }

    #[test]
    fn date_node_cannot_be_unrooted() {
        let mut g = graph_with(&[], &[(1, "2020-11-10"), (2, "task")]);
        assert_eq!(g.link(2, 1), Err(LinkError::CannotUnrootDateNode));
    }

    #[test]
    fn status_and_backprop_partial() {
        // 1 -> 2 -> 3, 1 -> 4
        let mut g = graph_with(
            &[(1, 2), (2, 3), (1, 4)],
            &[(1, "r"), (2, "a"), (3, "b"), (4, "c")],
        );
        assert_eq!(g.status(1), Status::Inactive);
        g.get_mut(3).unwrap().completed = Some(100);
        assert_eq!(g.status(2), Status::InProgress);
        assert_eq!(g.status(1), Status::InProgress);
        // Backprop from 3 completes 2, but not 1 (child 4 is still open).
        let updates = g.backprop(3);
        assert_eq!(updates, vec![(2, Some(100))]);
        assert_eq!(g.status(1), Status::InProgress);
        // Completing 4 as well makes all children of 1 done -> 1 completed
        // with its first child's (2) completion time.
        g.get_mut(4).unwrap().completed = Some(200);
        let updates = g.backprop(4);
        assert_eq!(updates, vec![(1, Some(100))]);
        assert_eq!(g.status(1), Status::Completed);
    }

    #[test]
    fn backprop_all_children_completed() {
        let mut g = graph_with(&[(1, 2), (1, 3)], &[(1, "r"), (2, "a"), (3, "b")]);
        g.get_mut(2).unwrap().completed = Some(100);
        g.get_mut(3).unwrap().completed = Some(150);
        let updates = g.backprop(2);
        assert_eq!(updates, vec![(1, Some(100))]);
        assert_eq!(g.get(1).unwrap().completed, Some(100));
        assert_eq!(g.status(1), Status::Completed);
        // uncheck one child -> parent no longer completed (but still in
        // progress, since the other child remains completed)
        g.get_mut(3).unwrap().completed = None;
        let updates = g.backprop(3);
        assert_eq!(updates, vec![(1, None)]);
        assert_eq!(g.status(1), Status::InProgress);
    }

    #[test]
    fn descendants_and_leaves() {
        let g = graph_with(
            &[(1, 2), (2, 3), (1, 4), (5, 3)],
            &[(1, "r"), (2, "a"), (3, "b"), (4, "c"), (5, "other")],
        );
        assert_eq!(g.descendant_ids(1), vec![2, 3, 4]);
        assert_eq!(g.leaf_ids(1), vec![3, 4]);
        assert_eq!(g.ancestor_ids(3), vec![1, 2, 5]);
        assert_eq!(g.root_ids(), vec![1, 5]);
    }

    #[test]
    fn completed_on_date() {
        // 2020-11-10 12:00 local completed on 2020-11-10 (day starts 4AM)
        let day = NaiveDate::parse_from_str("2020-11-10", "%Y-%m-%d").unwrap();
        let noon = Local
            .from_local_datetime(&day.and_hms_opt(12, 0, 0).unwrap())
            .unwrap();
        let mut n = node(1, "t");
        n.completed = Some(noon.timestamp());
        assert!(n.is_completed_on_date("2020-11-10", DAY_START_OFFSET_HOURS));
        assert!(!n.is_completed_on_date("2020-11-11", DAY_START_OFFSET_HOURS));
        // 2020-11-10 02:00 local is still "2020-11-09" for grit (day starts at 4AM)
        let two_am = Local
            .from_local_datetime(&day.and_hms_opt(2, 0, 0).unwrap())
            .unwrap();
        n.completed = Some(two_am.timestamp());
        assert!(!n.is_completed_on_date("2020-11-10", DAY_START_OFFSET_HOURS));
        assert!(n.is_completed_on_date("2020-11-09", DAY_START_OFFSET_HOURS));
    }
}
