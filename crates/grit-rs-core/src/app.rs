//! Business logic layer, mirroring the Go `app` package: selectors
//! (id / date / alias), node operations and tree import.

use std::io::BufRead;
use std::path::{Path, PathBuf};

use crate::config::BackendConfig;
use crate::flatfile::FlatFileStore;
use crate::model::{
    Graph, Node, NodeId, TreeSpec, is_date_name, validate_node_alias, validate_node_name,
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

/// A parsed selector: either a concrete node id, or a well-formed date that
/// doesn't exist in the DB yet (a "mock" date node, id 0 in the Go original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolved {
    /// ? (see source).
    Id(NodeId),
    /// ? (see source).
    MockDate(String),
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
        match self.resolve(parent)? {
            Resolved::MockDate(date) => {
                let id = self.store.create_child_of_date_node(&date, name)?;
                let pid = self
                    .store
                    .get_node_by_name(&date)?
                    .map(|r| r.id)
                    .unwrap_or(0);
                Ok((id, pid))
            }
            Resolved::Id(0) => Err(AppError::NotFound(t!("err-parent-not-found"))),
            Resolved::Id(pid) => {
                if self.store.get_node(pid)?.is_none() {
                    return Err(AppError::NotFound(t!("err-parent-not-found")));
                }
                let id = self.store.create_node(name, Some(pid))?;
                Ok((id, pid))
            }
        }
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
        match self.resolve(parent)? {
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
            && is_date_name(&row.name)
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

    /// Create a link origin -> dest.
    pub fn link(&self, origin: &str, dest: &str) -> Result<(), AppError> {
        let dest_id = match self.resolve(dest)? {
            Resolved::Id(id) if id > 0 => id,
            _ => return Err(AppError::NotFound(t!("err-link-target-not-found"))),
        };
        match self.resolve(origin)? {
            Resolved::MockDate(date) => {
                Ok(self.store.create_link_from_date_node(&date, dest_id)?)
            }
            Resolved::Id(0) => Err(AppError::NotFound(t!("err-link-origin-not-found"))),
            Resolved::Id(origin_id) => Ok(self.store.create_link(origin_id, dest_id)?),
        }
    }

    /// Remove a link.
    pub fn unlink(&self, origin: &str, dest: &str) -> Result<(), AppError> {
        let origin_id = self.resolve_id(origin)?;
        let dest_id = self.resolve_id(dest)?;
        if origin_id == 0 || dest_id == 0 {
            return Err(AppError::NotFound(t!("err-link-not-found")));
        }
        Ok(self.store.delete_link(origin_id, dest_id)?)
    }

    /// Moves a node from one parent to another: removes `origin -> node` and
    /// creates `target -> node`, atomically, with multitree validation
    /// (upstream PR #32 `move NODE ORIGIN TARGET`, issue #9). `target` may be
    /// a date (the date node is created if needed).
    pub fn move_node(&self, node: &str, origin: &str, target: &str) -> Result<(), AppError> {
        let node_id = self.resolve_id(node)?;
        let origin_id = self.resolve_id(origin)?;
        match self.resolve(target)? {
            Resolved::MockDate(d) => {
                Ok(self.store.move_node_link(node_id, origin_id, 0, Some(&d))?)
            }
            Resolved::Id(0) => Err(AppError::NotFound(t!("err-target-not-found"))),
            Resolved::Id(t) => Ok(self.store.move_node_link(node_id, origin_id, t, None)?),
        }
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
        Ok(self.store.delete_node(id)?)
    }

    /// Delete a node and its single-parent descendants.
    pub fn remove_node_recursive(&self, selector: &str) -> Result<Vec<NodeRow>, AppError> {
        let id = self.resolve_id(selector)?;
        Ok(self.store.delete_node_recursive(id)?)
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
            if !is_date_name(&row.name)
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
            if is_date_name(&row.name)
                && let Some(g) = self.store.get_graph(row.id)?
            {
                out.push(g);
            }
        }
        Ok(out)
    }

    /// Names of all date nodes (root nodes whose name is a `YYYY-MM-DD` date).
    /// Unlike `date_nodes`, immune to cross-links: `get_graph` is a
    /// bidirectional BFS, so a date node's graph may contain another date
    /// node reached through a multi-parent task.
    pub fn date_node_names(&self) -> Result<Vec<String>, AppError> {
        Ok(self
            .store
            .get_roots()?
            .into_iter()
            .filter(|r| is_date_name(&r.name))
            .map(|r| r.name)
            .collect())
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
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
        assert_eq!(g.get(bread).unwrap().parents.len(), 2);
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
        assert_eq!(g.get(t).unwrap().parents, vec![proj]);
        // date node emptied and auto-deleted
        assert!(a.store.get_node(date_id).unwrap().is_none());
        // move to another date
        a.move_node(&t.to_string(), &proj.to_string(), "2020-11-12")
            .unwrap();
        let g = a.get_graph("2020-11-12").unwrap().unwrap();
        let d = g.root_ids()[0];
        assert_eq!(g.get(t).unwrap().parents, vec![d]);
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
