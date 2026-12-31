//! SQLite storage layer. The base schema (`nodes`, `links`) is identical to
//! the Go original's `graph.db`; `PRAGMA user_version = 2` adds a nullable
//! `node_uid` column (stable iCal UID per node) and a `meta` key/value table
//! (persisted UI state). v1 databases are migrated transparently on open.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use crate::date;
use rusqlite::{Connection, OptionalExtension, params};

use crate::model::{
    Graph, GritGraphExt, LinkError, Node, NodeId, NodeKind, TreeSpec, is_date_name, merge_graph,
    node_kind_key, sort_graph_by_id,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// A node row as stored in SQLite.
pub struct NodeRow {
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
}

/// Counters of one date node for the calendar view: `total`/`open` count the
/// node's whole subtree (recursive), not just its direct children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateStat {
    /// ? (see source).
    pub date: String,
    /// ? (see source).
    pub total: i64,
    /// ? (see source).
    pub open: i64,
}

/// For one root date node: whether the parents of its descendant tasks lead
/// (following parents up to their root) to a date root and/or to an undated
/// root. Used to color the calendar day cells (solid or diagonal split).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateParentKinds {
    /// ? (see source).
    pub date: String,
    /// ? (see source).
    pub date_root: bool,
    /// ? (see source).
    pub undated_root: bool,
}

#[derive(Default)]
struct DateCell {
    total: HashSet<NodeId>,
    open: HashSet<NodeId>,
    date_root: bool,
    undated_root: bool,
}

impl From<NodeRow> for Node {
    fn from(r: NodeRow) -> Node {
        let mut node = Node::new(r.id, r.name);
        node.alias = r.alias;
        node.created = r.created;
        node.completed = r.completed;
        node
    }
}

#[derive(Debug, thiserror::Error)]
/// StoreError (see source).
pub enum StoreError {
    #[error(transparent)]
    /// ? (see source).
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    /// ? (see source).
    Io(#[from] std::io::Error),
    #[error("{}", crate::i18n::t_args("err-node-not-found-id", &[("id", .0.to_string())]))]
    /// ? (see source).
    NodeNotFound(NodeId),
    #[error("{}", crate::i18n::t_args("err-store-link-not-found", &[("origin", .0.to_string()), ("dest", .1.to_string())]))]
    /// ? (see source).
    LinkNotFound(NodeId, NodeId),
    #[error("{}", crate::i18n::t("err-parent-not-found"))]
    /// Parent node not found.
    ParentNotFound,
    #[error("{}", crate::i18n::t("err-alias-exists"))]
    /// AliasExists (see source).
    AliasExists,
    #[error("{}", crate::model::link_error_message(.0))]
    /// Link validation error (localized via `err-link-*` keys).
    Link(#[from] LinkError),
    #[error("{}", crate::i18n::t_args("err-store-corrupt", &[("detail", .0.clone())]))]
    /// ? (see source).
    Corrupt(String),
    #[error("{}", crate::i18n::t_args("err-store-version", &[("version", .0.to_string())]))]
    /// ? (see source).
    UnsupportedVersion(i64),
    #[error("{}", crate::i18n::t_args("err-store-invalid-name", &[("detail", .0.clone())]))]
    /// ? (see source).
    InvalidName(String),
    #[error("{}", crate::i18n::t("err-store-readonly"))]
    /// The store was opened read-only; writes are rejected.
    ReadOnly,
    #[error("{}", crate::i18n::t_args("err-backend-unsupported", &[("backend", .0.to_string())]))]
    /// Unknown storage backend.
    UnsupportedBackend(String),
}

/// How a store is opened: read-write (migrating v1 -> v2 in place) or read-only
/// (a v1 file is loaded into memory and migrated there, the original file is
/// never modified).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OpenMode {
    /// Read-write; a v1 database is migrated to v2 in place on open.
    #[default]
    ReadWrite,
    /// Read-only; the source file is never modified (v1 files are copied to an
    /// in-memory database and migrated there).
    ReadOnly,
}

/// SQLite storage (schema v1 compatible, migrated to v2 on open).
pub struct Store {
    conn: Connection,
    path: PathBuf,
    readonly: bool,
}

fn row_to_node_row(row: &rusqlite::Row) -> rusqlite::Result<NodeRow> {
    Ok(NodeRow {
        id: row.get(0)?,
        name: row.get(1)?,
        alias: row.get(2)?,
        created: row.get(3)?,
        completed: row.get(4)?,
    })
}

const NODE_COLS: &str = "node_id, node_name, node_alias, node_created, node_completed";

fn node_kinds_c(conn: &Connection) -> Result<HashMap<NodeId, NodeKind>, StoreError> {
    let mut stmt = conn.prepare("SELECT key, value FROM meta")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut kinds = HashMap::new();
    for row in rows {
        let (key, value) = row?;
        if let Some(id) = key
            .strip_prefix("node_kind:")
            .and_then(|suffix| suffix.parse::<NodeId>().ok())
            && let Some(kind) = NodeKind::parse(&value)
        {
            kinds.insert(id, kind);
        }
    }
    Ok(kinds)
}

fn node_from_row_kinds(row: NodeRow, kinds: &HashMap<NodeId, NodeKind>) -> Node {
    let mut node = Node::from(row);
    if kinds.get(&node.id) == Some(&NodeKind::Date) {
        node.set_date_root(true);
    }
    node
}

fn set_node_kind_c(conn: &Connection, id: NodeId, kind: NodeKind) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO meta(key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![node_kind_key(id), kind.as_str()],
    )?;
    Ok(())
}

fn delete_node_row_c(conn: &Connection, id: NodeId) -> Result<(), StoreError> {
    conn.execute("DELETE FROM nodes WHERE node_id = ?1", params![id])?;
    conn.execute(
        "DELETE FROM meta WHERE key = ?1",
        params![node_kind_key(id)],
    )?;
    Ok(())
}

fn create_tree_rec(
    conn: &Connection,
    spec: &TreeSpec,
    parent: Option<NodeId>,
) -> Result<NodeId, StoreError> {
    let id = Store::create_node_c(conn, &spec.name, parent)?;
    for c in &spec.children {
        create_tree_rec(conn, c, Some(id))?;
    }
    Ok(id)
}

fn node_to_row(n: &Node) -> NodeRow {
    NodeRow {
        id: n.id,
        name: n.name.clone(),
        alias: n.alias.clone(),
        created: n.created,
        completed: n.completed,
    }
}

impl Store {
    /// Open (or create) the database at the given path, read-write.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::open_with(path, OpenMode::ReadWrite)
    }

    /// Open the database at `path` in the given mode. In [`OpenMode::ReadOnly`]
    /// the file is opened with SQLite's READ_ONLY flag and backed up into an
    /// in-memory connection, so a v1 database can be read (and migrated) without
    /// ever modifying the original file.
    pub fn open_with(path: &Path, mode: OpenMode) -> Result<Self, StoreError> {
        match mode {
            OpenMode::ReadWrite => {
                if let Some(parent) = path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent)?;
                }
                let conn = Connection::open(path)?;
                Self::init_conn(conn, path.to_path_buf())
            }
            OpenMode::ReadOnly => {
                use rusqlite::OpenFlags;
                let file = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                let mut mem = Connection::open_in_memory()?;
                {
                    let backup = rusqlite::backup::Backup::new(&file, &mut mem)?;
                    backup.run_to_completion(5, std::time::Duration::from_millis(100), None)?;
                }
                drop(file);
                let mut store = Self::init_conn(mem, path.to_path_buf())?;
                store.readonly = true;
                Ok(store)
            }
        }
    }

    /// Whether this store rejects writes.
    pub fn is_readonly(&self) -> bool {
        self.readonly
    }

    fn ensure_writable(&self) -> Result<(), StoreError> {
        if self.readonly {
            return Err(StoreError::ReadOnly);
        }
        Ok(())
    }

    /// Open a temporary in-memory database.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::init_conn(Connection::open_in_memory()?, PathBuf::from(":memory:"))
    }

    /// Path of the database file (`:memory:` for in-memory stores).
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn init_conn(conn: Connection, path: PathBuf) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let store = Store {
            conn,
            path,
            readonly: false,
        };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), StoreError> {
        let v: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if v < 0 {
            return Err(StoreError::Corrupt("negative user_version".into()));
        }
        if v > 2 {
            return Err(StoreError::UnsupportedVersion(v));
        }
        if v == 0 {
            self.conn.execute_batch(
                "CREATE TABLE nodes (
                    node_id INTEGER PRIMARY KEY,
                    node_name VARCHAR(100) NOT NULL,
                    node_alias VARCHAR(100) DEFAULT NULL,
                    node_created INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
                    node_completed INTEGER DEFAULT NULL,
                    UNIQUE(node_alias)
                );
                CREATE TABLE links (
                    link_id INTEGER PRIMARY KEY,
                    origin_id INTEGER NOT NULL,
                    dest_id INTEGER NOT NULL,
                    FOREIGN KEY (origin_id) REFERENCES nodes (node_id) ON DELETE CASCADE,
                    FOREIGN KEY (dest_id) REFERENCES nodes (node_id) ON DELETE CASCADE,
                    CHECK(origin_id != dest_id),
                    UNIQUE(origin_id, dest_id)
                );
                PRAGMA user_version = 1;",
            )?;
        }
        if v <= 1 {
            // v1 -> v2: stable iCal UID per node + key/value metadata table.
            self.conn.execute_batch(
                "ALTER TABLE nodes ADD COLUMN node_uid TEXT DEFAULT NULL;
                CREATE UNIQUE INDEX IF NOT EXISTS idx_nodes_uid ON nodes(node_uid) WHERE node_uid IS NOT NULL;
                CREATE TABLE IF NOT EXISTS meta (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                PRAGMA user_version = 2;",
            )?;
        }
        Ok(())
    }

    // ----- reads -----

    fn node_row_c(conn: &Connection, id: NodeId) -> Result<Option<NodeRow>, StoreError> {
        Ok(conn
            .query_row(
                &format!("SELECT {NODE_COLS} FROM nodes WHERE node_id = ?1"),
                params![id],
                row_to_node_row,
            )
            .optional()?)
    }

    /// Fetch a node row by id.
    pub fn get_node(&self, id: NodeId) -> Result<Option<NodeRow>, StoreError> {
        Self::node_row_c(&self.conn, id)
    }

    /// Fetch a node row by name.
    pub fn get_node_by_name(&self, name: &str) -> Result<Option<NodeRow>, StoreError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {NODE_COLS} FROM nodes WHERE node_name = ?1"),
                params![name],
                row_to_node_row,
            )
            .optional()?)
    }

    /// Fetch a node row by alias.
    pub fn get_node_by_alias(&self, alias: &str) -> Result<Option<NodeRow>, StoreError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {NODE_COLS} FROM nodes WHERE node_alias = ?1"),
                params![alias],
                row_to_node_row,
            )
            .optional()?)
    }

    /// All root nodes (no parents).
    pub fn get_roots(&self) -> Result<Vec<NodeRow>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {NODE_COLS} FROM nodes
             WHERE NOT EXISTS(SELECT 1 FROM links WHERE dest_id = node_id)
             ORDER BY node_id"
        ))?;
        let rows = stmt.query_map([], row_to_node_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn parent_rows_c(conn: &Connection, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        let mut stmt = conn.prepare(&format!(
            "SELECT n.{NODE_COLS} FROM nodes n JOIN links l ON l.origin_id = n.node_id WHERE l.dest_id = ?1 ORDER BY n.node_id"
        ))?;
        let rows = stmt.query_map(params![id], row_to_node_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn child_rows_c(conn: &Connection, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        let mut stmt = conn.prepare(&format!(
            "SELECT n.{NODE_COLS} FROM nodes n JOIN links l ON l.dest_id = n.node_id WHERE l.origin_id = ?1 ORDER BY n.node_id"
        ))?;
        let rows = stmt.query_map(params![id], row_to_node_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Builds the whole connected component of `id` as an in-memory multitree
    /// via BFS over links in both directions (like the Go `getGraph`).
    fn graph_c(conn: &Connection, id: NodeId) -> Result<Option<Graph>, StoreError> {
        let Some(row) = Self::node_row_c(conn, id)? else {
            return Ok(None);
        };
        let kinds = node_kinds_c(conn)?;
        let mut graph: Graph = Graph::new();
        graph.add_node(node_from_row_kinds(row, &kinds));
        let mut queue: VecDeque<NodeId> = VecDeque::from([id]);
        let mut visited: HashSet<NodeId> = HashSet::from([id]);
        while let Some(cur) = queue.pop_front() {
            for p in Self::parent_rows_c(conn, cur)? {
                let pid = p.id;
                if visited.insert(pid) {
                    graph.add_node(node_from_row_kinds(p, &kinds));
                    queue.push_back(pid);
                }
                if !graph.has_child(pid, cur) {
                    graph.link(pid, cur).map_err(|e| {
                        StoreError::Corrupt(format!("invalid link {pid}->{cur}: {e}"))
                    })?;
                }
            }
            for c in Self::child_rows_c(conn, cur)? {
                let cid = c.id;
                if visited.insert(cid) {
                    graph.add_node(node_from_row_kinds(c, &kinds));
                    queue.push_back(cid);
                }
                if !graph.has_child(cur, cid) {
                    graph.link(cur, cid).map_err(|e| {
                        StoreError::Corrupt(format!("invalid link {cur}->{cid}: {e}"))
                    })?;
                }
            }
        }
        Ok(Some(sort_graph_by_id(&graph)?))
    }

    /// get_graph (see source).
    pub fn get_graph(&self, id: NodeId) -> Result<Option<Graph>, StoreError> {
        Self::graph_c(&self.conn, id)
    }

    // ----- writes -----

    fn apply_backprop_c(conn: &Connection, start: NodeId) -> Result<(), StoreError> {
        let mut g = Self::graph_c(conn, start)?.ok_or(StoreError::NodeNotFound(start))?;
        for (id, val) in g.backprop(start) {
            conn.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![val, id],
            )?;
        }
        Ok(())
    }

    fn create_link_c(conn: &Connection, origin: NodeId, dest: NodeId) -> Result<(), StoreError> {
        let mut g = Self::graph_c(conn, origin)?.ok_or(StoreError::NodeNotFound(origin))?;
        if !g.nodes().contains_key(&dest) {
            let g2 = Self::graph_c(conn, dest)?.ok_or(StoreError::NodeNotFound(dest))?;
            merge_graph(&mut g, &g2)?;
        }
        g.link(origin, dest)?;
        conn.execute(
            "INSERT INTO links (origin_id, dest_id) VALUES (?1, ?2)",
            params![origin, dest],
        )?;
        Self::apply_backprop_c(conn, origin)?;
        Ok(())
    }

    fn create_node_c(
        conn: &Connection,
        name: &str,
        parent_id: Option<NodeId>,
    ) -> Result<NodeId, StoreError> {
        conn.execute("INSERT INTO nodes (node_name) VALUES (?1)", params![name])?;
        let id = conn.last_insert_rowid();
        if let Some(p) = parent_id {
            if Self::node_row_c(conn, p)?.is_none() {
                return Err(StoreError::ParentNotFound);
            }
            Self::create_link_c(conn, p, id)?;
        }
        Ok(id)
    }

    /// Creates a node (optionally linked to a parent). Transactional.
    pub fn create_node(&self, name: &str, parent_id: Option<NodeId>) -> Result<NodeId, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let id = Self::create_node_c(&tx, name, parent_id)?;
        tx.commit()?;
        Ok(id)
    }

    fn date_node_id_c(conn: &Connection, date: &str) -> Result<NodeId, StoreError> {
        if date::parse_stamp(date).is_none() {
            return Err(StoreError::InvalidName(crate::t!(
                "err-date-name",
                "date" => date
            )));
        }
        if let Some(row) = conn
            .query_row(
                &format!("SELECT {NODE_COLS} FROM nodes WHERE node_name = ?1"),
                params![date],
                row_to_node_row,
            )
            .optional()?
        {
            let kinds = node_kinds_c(conn)?;
            if is_date_name(&row.name) || kinds.get(&row.id) == Some(&NodeKind::Date) {
                return Ok(row.id);
            }
            return Err(StoreError::InvalidName(crate::t!(
                "err-date-name-conflict",
                "date" => date
            )));
        }
        let id = Self::create_node_c(conn, date, None)?;
        set_node_kind_c(conn, id, NodeKind::Date)?;
        Ok(id)
    }

    /// Creates a node as a child of the given date node, creating the date
    /// node first if needed.
    pub fn create_child_of_date_node(&self, date: &str, name: &str) -> Result<NodeId, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let date_id = Self::date_node_id_c(&tx, date)?;
        let id = Self::create_node_c(&tx, name, Some(date_id))?;
        tx.commit()?;
        Ok(id)
    }

    /// Create a link between existing nodes.
    pub fn create_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        Self::create_link_c(&tx, origin, dest)?;
        tx.commit()?;
        Ok(())
    }

    /// Create a link from a date node (created if needed).
    pub fn create_link_from_date_node(&self, date: &str, dest: NodeId) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let date_id = Self::date_node_id_c(&tx, date)?;
        Self::create_link_c(&tx, date_id, dest)?;
        tx.commit()?;
        Ok(())
    }

    /// Creates a whole tree (used by `import`). Transactional.
    pub fn create_tree(
        &self,
        spec: &TreeSpec,
        parent_id: Option<NodeId>,
    ) -> Result<NodeId, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let id = create_tree_rec(&tx, spec, parent_id)?;
        tx.commit()?;
        Ok(id)
    }

    /// Import a tree under a date node (created if needed).
    pub fn create_tree_as_child_of_date_node(
        &self,
        date: &str,
        spec: &TreeSpec,
    ) -> Result<NodeId, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let date_id = Self::date_node_id_c(&tx, date)?;
        let id = create_tree_rec(&tx, spec, Some(date_id))?;
        tx.commit()?;
        Ok(id)
    }

    /// Marks the node (and all its descendants) completed, or reverts them
    /// to inactive, then propagates the change upward. Transactional.
    #[allow(deprecated)] // payload-only edit; update_payload would fully validate each stale graph
    pub fn set_checked(&self, id: NodeId, check: bool) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let mut g = Self::graph_c(&tx, id)?.ok_or(StoreError::NodeNotFound(id))?;
        let now = check.then(date::now_timestamp);
        let mut targets = vec![id];
        targets.extend(g.descendant_ids(id));
        for t in targets {
            tx.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![now, t],
            )?;
            if let Some(n) = g.get_mut(t) {
                n.completed = now;
            }
        }
        for (uid, val) in g.backprop(id) {
            tx.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![val, uid],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Rename a node.
    pub fn rename_node(&self, id: NodeId, name: &str) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let n = self.conn.execute(
            "UPDATE nodes SET node_name = ?1 WHERE node_id = ?2",
            params![name, id],
        )?;
        if n == 0 {
            return Err(StoreError::NodeNotFound(id));
        }
        Ok(())
    }

    /// Set or clear a node alias.
    pub fn set_alias(&self, id: NodeId, alias: Option<&str>) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let r = self.conn.execute(
            "UPDATE nodes SET node_alias = ?1 WHERE node_id = ?2",
            params![alias, id],
        );
        match r {
            Ok(0) => Err(StoreError::NodeNotFound(id)),
            Ok(_) => Ok(()),
            Err(e) => {
                if let rusqlite::Error::SqliteFailure(ext, _) = &e
                    && ext.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
                {
                    return Err(StoreError::AliasExists);
                }
                Err(e.into())
            }
        }
    }

    /// Deletes a single node, auto-deletes its emptied date-node parents and
    /// propagates status upward. Returns the orphaned children.
    pub fn delete_node(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let mut g = Self::graph_c(&tx, id)?.ok_or(StoreError::NodeNotFound(id))?;
        let parents = g.parents(id).to_vec();
        let children = g.children(id).to_vec();
        delete_node_row_c(&tx, id)?;
        // Auto-delete any empty date nodes among the parents.
        for &p in &parents {
            let Some(pn) = g.get(p) else { continue };
            if pn.is_date_root() && g.children(p).len() == 1 {
                delete_node_row_c(&tx, p)?;
            }
        }
        for (uid, val) in g.backprop(id) {
            tx.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![val, uid],
            )?;
        }
        tx.commit()?;
        Ok(children
            .iter()
            .filter_map(|&c| Self::node_row_c(&self.conn, c).ok().flatten())
            .collect())
    }

    /// Deletes the node and all descendants that have a single parent.
    /// Multi-parent descendants survive (unlinked). Returns deleted rows.
    pub fn delete_node_recursive(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let mut g = Self::graph_c(&tx, id)?.ok_or(StoreError::NodeNotFound(id))?;
        let mut deleted = vec![g.get(id).expect("graph built from this id").clone()];
        delete_node_row_c(&tx, id)?;
        for d in g.descendant_ids(id) {
            let dn = g.get(d).expect("descendant in graph");
            if g.parents(d).len() == 1 {
                delete_node_row_c(&tx, d)?;
                deleted.push(dn.clone());
            }
        }
        // Auto-delete emptied date-node parents of the removed root.
        for &p in &g.parents(id).to_vec() {
            if let Some(pn) = g.get(p)
                && pn.is_date_root()
                && g.children(p).len() == 1
            {
                delete_node_row_c(&tx, p)?;
            }
        }
        for (uid, val) in g.backprop(id) {
            tx.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![val, uid],
            )?;
        }
        tx.commit()?;
        Ok(deleted.iter().map(node_to_row).collect())
    }

    /// All nodes in the database, ordered by id.
    pub fn all_nodes(&self) -> Result<Vec<NodeRow>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(&format!("SELECT {NODE_COLS} FROM nodes ORDER BY node_id"))?;
        let rows = stmt.query_map([], row_to_node_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// The whole database as a single graph (every node and every link).
    pub fn full_graph(&self) -> Result<Graph, StoreError> {
        let mut g: Graph = Graph::new();
        let kinds = node_kinds_c(&self.conn)?;
        for row in self.all_nodes()? {
            g.add_node(node_from_row_kinds(row, &kinds));
        }
        let mut stmt = self.conn.prepare("SELECT origin_id, dest_id FROM links")?;
        let links = stmt.query_map([], |r| Ok((r.get::<_, NodeId>(0)?, r.get::<_, NodeId>(1)?)))?;
        for link in links {
            let (o, d) = link?;
            g.link(o, d)
                .map_err(|e| StoreError::Corrupt(format!("invalid link {o}->{d}: {e}")))?;
        }
        sort_graph_by_id(&g).map_err(StoreError::Link)
    }

    /// Case-insensitive substring search on node names.
    pub fn find_nodes(&self, pattern: &str) -> Result<Vec<NodeRow>, StoreError> {
        let pat = format!("%{}%", pattern.to_lowercase());
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {NODE_COLS} FROM nodes WHERE lower(node_name) LIKE ?1 ORDER BY node_id"
        ))?;
        let rows = stmt.query_map(params![pat], row_to_node_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // ----- schema v2: iCal UID + metadata -----

    /// Read the iCal UID of a node.
    pub fn get_node_uid(&self, id: NodeId) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row(
                "SELECT node_uid FROM nodes WHERE node_id = ?1",
                params![id],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten())
    }

    /// Set the iCal UID of a node.
    pub fn set_node_uid(&self, id: NodeId, uid: Option<&str>) -> Result<(), StoreError> {
        self.ensure_writable()?;
        self.conn.execute(
            "UPDATE nodes SET node_uid = ?2 WHERE node_id = ?1",
            params![id, uid],
        )?;
        Ok(())
    }

    /// Fetch a node row by its iCal UID (schema v2).
    pub fn get_node_by_uid(&self, uid: &str) -> Result<Option<NodeRow>, StoreError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {NODE_COLS} FROM nodes WHERE node_uid = ?1"),
                params![uid],
                row_to_node_row,
            )
            .optional()?)
    }

    /// Read a UI metadata key (schema v2 `meta` table).
    pub fn meta_get(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
                r.get::<_, Option<String>>(0)
            })
            .optional()?
            .flatten())
    }

    /// Write a UI metadata key.
    pub fn meta_set(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.ensure_writable()?;
        self.conn.execute(
            "INSERT INTO meta(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Delete a metadata key (issue #62: cleanup of orphan link roles).
    pub fn meta_delete(&self, key: &str) -> Result<(), StoreError> {
        self.ensure_writable()?;
        self.conn
            .execute("DELETE FROM meta WHERE key = ?1", params![key])?;
        Ok(())
    }

    /// Project every explicit date root onto the strict days of `[from, to]`.
    /// Descendant ids are deduplicated per day so a task linked to both a day
    /// and a meeting instant is counted only once.
    fn date_cells(&self, from: &str, to: &str) -> Result<BTreeMap<String, DateCell>, StoreError> {
        if !is_date_name(from) || !is_date_name(to) || from > to {
            return Err(StoreError::InvalidName(crate::t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        }
        let Some(from_day) = date::parse_date(from) else {
            return Err(StoreError::InvalidName(crate::t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        };
        let Some(to_day) = date::parse_date(to) else {
            return Err(StoreError::InvalidName(crate::t!(
                "err-date-range",
                "from" => from,
                "to" => to
            )));
        };
        let graph = self.full_graph()?;
        let mut cells: BTreeMap<String, DateCell> = BTreeMap::new();
        for root in graph.root_ids() {
            let Some(node) = graph.get(root) else {
                continue;
            };
            if !node.is_date_root() {
                continue;
            }
            let Some(stamp) = date::parse_stamp(&node.name) else {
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
            let descendants = graph.descendant_ids(root);
            let mut kinds: HashMap<NodeId, (bool, bool)> = HashMap::new();
            for &descendant in &descendants {
                let mut date_root = false;
                let mut undated_root = false;
                for &parent in graph.parents(descendant) {
                    let mut stack = vec![parent];
                    let mut seen = HashSet::new();
                    while let Some(current) = stack.pop() {
                        if !seen.insert(current) {
                            continue;
                        }
                        let Some(parent_node) = graph.get(current) else {
                            continue;
                        };
                        if graph.parents(current).is_empty() {
                            if parent_node.is_date_root() {
                                date_root = true;
                            } else {
                                undated_root = true;
                            }
                        } else {
                            stack.extend(graph.parents(current).iter().copied());
                        }
                    }
                }
                kinds.insert(descendant, (date_root, undated_root));
            }

            let mut day = start;
            loop {
                let key = date::format_date(&day).unwrap_or_default();
                let cell = cells.entry(key).or_default();
                for &descendant in &descendants {
                    cell.total.insert(descendant);
                    if graph
                        .get(descendant)
                        .is_some_and(|node| node.completed.is_none())
                    {
                        cell.open.insert(descendant);
                    }
                    let (date_root, undated_root) =
                        kinds.get(&descendant).copied().unwrap_or((false, false));
                    cell.date_root |= date_root;
                    cell.undated_root |= undated_root;
                }
                if day == end {
                    break;
                }
                day += date::Duration::days(1);
            }
        }
        Ok(cells)
    }

    /// Per-date-node counters for the calendar view: for every root node
    /// whose name is a `YYYY-MM-DD` date in `[from, to]`, the size of its
    /// whole subtree (`total`, recursive; a multi-parent node is counted once
    /// per date) and how many descendants are still open (`open`).
    pub fn date_stats(&self, from: &str, to: &str) -> Result<Vec<DateStat>, StoreError> {
        Ok(self
            .date_cells(from, to)?
            .into_iter()
            .map(|(date, cell)| DateStat {
                date,
                total: cell.total.len() as i64,
                open: cell.open.len() as i64,
            })
            .collect())
    }

    /// For every root date node in `[from, to]`, whether the parents of its
    /// descendant tasks resolve to a date root and/or an undated root (walk
    /// parents up to every reachable root). A descendant's parent set may
    /// span several trees (cross links), so all ancestor roots are visited.
    pub fn date_parent_kinds(
        &self,
        from: &str,
        to: &str,
    ) -> Result<Vec<DateParentKinds>, StoreError> {
        Ok(self
            .date_cells(from, to)?
            .into_iter()
            .map(|(date, cell)| DateParentKinds {
                date,
                date_root: cell.date_root,
                undated_root: cell.undated_root,
            })
            .collect())
    }

    /// Atomically moves the link `origin -> node` to `target -> node`
    /// (upstream PR #32 `move`): validates the new link first, then swaps.
    /// `target_date`, if given, is a not-yet-existing date node to create.
    pub fn move_node_link(
        &self,
        node: NodeId,
        origin: NodeId,
        target: NodeId,
        target_date: Option<&str>,
    ) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let mut g = Self::graph_c(&tx, node)?.ok_or(StoreError::NodeNotFound(node))?;
        if !g.has_child(origin, node) {
            return Err(StoreError::LinkNotFound(origin, node));
        }
        // resolve/create the target
        let target_id = match target_date {
            Some(date) => Self::date_node_id_c(&tx, date)?,
            None => {
                if Self::node_row_c(&tx, target)?.is_none() {
                    return Err(StoreError::NodeNotFound(target));
                }
                target
            }
        };
        if !g.nodes().contains_key(&target_id) {
            let g2 = Self::graph_c(&tx, target_id)?.ok_or(StoreError::NodeNotFound(target_id))?;
            merge_graph(&mut g, &g2)?;
        }
        if target_id == origin {
            // moving to the same parent: no-op
            tx.commit()?;
            return Ok(());
        }
        // Validate the RESULT of the move: clone the graph, remove the old
        // link first, then check the new edge. Validating with the old link
        // still present wrongly rejects moves inside the same tree (a->b and
        // a->c, moving c under b: while a->c is still there, c looks
        // reachable by two paths from a and is reported as a diamond, but
        // the move yields the plain chain a->b->c).
        let mut gv = g.clone();
        gv.unlink(origin, node).map_err(StoreError::Link)?;
        // A cycle created by the move necessarily goes through the new edge
        // target->node (gv is acyclic), i.e. target is reachable from node.
        // Check it explicitly: when the new edge closes a cycle, the moved
        // subtree loses its last root and the root-based has_back_edge
        // inside validate_new_link would never visit it.
        if gv.descendant_ids(node).contains(&target_id) {
            return Err(StoreError::Link(LinkError::Cycle));
        }
        // Diamonds: after the unlink the moved node is still reachable from
        // a root (it becomes a root itself if `origin` was its only parent;
        // otherwise the cycle case above already returned), so a real
        // diamond created by the move is caught by has_diamond.
        if let Err(e) = gv.validate_new_link(target_id, node) {
            return Err(StoreError::Link(e));
        }
        g.unlink(origin, node).map_err(StoreError::Link)?;
        // apply: remove old link, maybe delete emptied date origin, add new link
        tx.execute(
            "DELETE FROM links WHERE origin_id = ?1 AND dest_id = ?2",
            params![origin, node],
        )?;
        let origin_is_date = g.get(origin).map(|n| n.is_date_root()).unwrap_or(false);
        if origin_is_date && g.children(origin).is_empty() {
            delete_node_row_c(&tx, origin)?;
        }
        tx.execute(
            "INSERT INTO links (origin_id, dest_id) VALUES (?1, ?2)",
            params![target_id, node],
        )?;
        g.link(target_id, node).map_err(StoreError::Link)?;
        for (uid, val) in g.backprop(node) {
            tx.execute(
                "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                params![val, uid],
            )?;
        }
        // backprop from the old origin as well (its status may change); if the
        // origin was a date node that got deleted, graph_c returns None
        if !origin_is_date && let Some(mut g2) = Self::graph_c(&tx, origin)? {
            for (uid, val) in g2.backprop(origin) {
                tx.execute(
                    "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                    params![val, uid],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Hot backup of the database to `dest` using SQLite's online backup API
    /// (upstream issue #25). Safe while the DB is in use.
    pub fn backup_to(&self, dest: &Path) -> Result<(), StoreError> {
        let mut dest_conn = Connection::open(dest)?;
        let backup = rusqlite::backup::Backup::new(&self.conn, &mut dest_conn)?;
        backup.run_to_completion(5, std::time::Duration::from_millis(100), None)?;
        Ok(())
    }

    /// Removes a link; auto-deletes the origin date node if it becomes empty.
    pub fn delete_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        let n = tx.execute(
            "DELETE FROM links WHERE origin_id = ?1 AND dest_id = ?2",
            params![origin, dest],
        )?;
        if n == 0 {
            return Err(StoreError::LinkNotFound(origin, dest));
        }
        let mut g = Self::graph_c(&tx, origin)?.ok_or(StoreError::NodeNotFound(origin))?;
        let is_date = g.get(origin).map(|n| n.is_date_root()).unwrap_or(false);
        let childless = g.children(origin).is_empty();
        if is_date && childless {
            delete_node_row_c(&tx, origin)?;
        } else {
            for (uid, val) in g.backprop(origin) {
                tx.execute(
                    "UPDATE nodes SET node_completed = ?1 WHERE node_id = ?2",
                    params![val, uid],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests {
    use super::*;
    use crate::model::is_date_name;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    #[test]
    fn schema_v2() {
        let s = store();
        let v: i64 = s
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 2);
        let tables: Vec<String> = s
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(tables, vec!["links", "meta", "nodes"]);
        // v2 additions: node_uid column + unique partial index
        let cols: Vec<String> = s
            .conn
            .prepare("PRAGMA table_info(nodes)")
            .unwrap()
            .query_map([], |r| r.get(1))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(cols.contains(&"node_uid".to_string()));
    }

    #[test]
    fn migrate_v1_to_v2() {
        // Build a v1 database by hand (upstream schema), then open it.
        let dir = std::env::temp_dir().join(format!("gritrs-mig-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("graph.db");
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE nodes (
                    node_id INTEGER PRIMARY KEY,
                    node_name VARCHAR(100) NOT NULL,
                    node_alias VARCHAR(100) DEFAULT NULL,
                    node_created INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
                    node_completed INTEGER DEFAULT NULL,
                    UNIQUE(node_alias)
                );
                CREATE TABLE links (
                    link_id INTEGER PRIMARY KEY,
                    origin_id INTEGER NOT NULL,
                    dest_id INTEGER NOT NULL,
                    FOREIGN KEY (origin_id) REFERENCES nodes (node_id) ON DELETE CASCADE,
                    FOREIGN KEY (dest_id) REFERENCES nodes (node_id) ON DELETE CASCADE,
                    CHECK(origin_id != dest_id),
                    UNIQUE(origin_id, dest_id)
                );
                INSERT INTO nodes(node_name) VALUES ('2020-11-10');
                PRAGMA user_version = 1;",
            )
            .unwrap();
        }
        let s = Store::open(&path).unwrap();
        let v: i64 = s
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 2);
        // old data still there, uid initially NULL
        let d = s.get_node_by_name("2020-11-10").unwrap().unwrap();
        assert_eq!(s.get_node_uid(d.id).unwrap(), None);
        // uid + meta usable, uid uniqueness enforced
        s.set_node_uid(d.id, Some("u-1")).unwrap();
        assert_eq!(s.get_node_by_uid("u-1").unwrap().unwrap().id, d.id);
        let other = s.create_node("x", None).unwrap();
        assert!(s.set_node_uid(other, Some("u-1")).is_err());
        s.meta_set("week_start", "sunday").unwrap();
        assert_eq!(s.meta_get("week_start").unwrap().as_deref(), Some("sunday"));
        s.meta_set("week_start", "monday").unwrap();
        assert_eq!(s.meta_get("week_start").unwrap().as_deref(), Some("monday"));
        assert_eq!(s.meta_get("nope").unwrap(), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn date_stats_counts_whole_subtree_recursively() {
        let s = store();
        let a = s.create_child_of_date_node("2020-11-10", "a").unwrap();
        let b = s.create_child_of_date_node("2020-11-10", "b").unwrap();
        s.create_node("a-child", Some(a)).unwrap(); // grandchild: counted too
        let c = s.create_child_of_date_node("2020-11-11", "c").unwrap();
        s.create_node("root task", None).unwrap();
        // multi-parent: c also linked under 2020-11-10 -> counted in both subtrees
        let d10 = s.get_node_by_name("2020-11-10").unwrap().unwrap();
        s.create_link(d10.id, c).unwrap();
        s.set_checked(b, true).unwrap();
        let stats = s.date_stats("2020-11-01", "2020-11-30").unwrap();
        assert_eq!(stats.len(), 2);
        assert_eq!(stats[0].date, "2020-11-10");
        assert_eq!(stats[0].total, 4); // a, a-child, b, c
        assert_eq!(stats[0].open, 3); // b is completed
        assert_eq!(stats[1].date, "2020-11-11");
        assert_eq!((stats[1].total, stats[1].open), (1, 1));
        // range filtering
        assert_eq!(s.date_stats("2020-11-11", "2020-12-31").unwrap().len(), 1);
        assert!(s.date_stats("2021-01-01", "2021-01-31").unwrap().is_empty());
        // invalid range rejected
        assert!(s.date_stats("nope", "2020-11-30").is_err());
        // an emptied date node is auto-deleted and disappears from the stats
        s.delete_node(b).unwrap();
        let stats = s.date_stats("2020-11-01", "2020-11-30").unwrap();
        assert_eq!(stats[0].total, 3); // a, a-child, c
    }

    #[test]
    fn create_and_check_propagates() {
        let s = store();
        let d = s.create_child_of_date_node("2020-11-10", "task a").unwrap();
        let date = s.get_node_by_name("2020-11-10").unwrap().unwrap();
        assert!(is_date_name(&date.name));
        let b = s.create_node("task b", Some(date.id)).unwrap();
        let c = s.create_node("task c", Some(d)).unwrap();

        // graph: date -> a -> c, date -> b
        let g = s.get_graph(date.id).unwrap().unwrap();
        assert_eq!(g.status(date.id), crate::model::Status::Inactive);
        assert_eq!(g.status(d), crate::model::Status::Inactive);

        s.set_checked(c, true).unwrap();
        let g = s.get_graph(date.id).unwrap().unwrap();
        assert_eq!(g.status(c), crate::model::Status::Completed);
        // d's only child is c -> d becomes completed too (all children done)
        assert_eq!(g.status(d), crate::model::Status::Completed);
        // but the date node still has open child b -> in progress
        assert_eq!(g.status(date.id), crate::model::Status::InProgress);

        s.set_checked(d, true).unwrap(); // checks d and c
        s.set_checked(b, true).unwrap();
        let g = s.get_graph(date.id).unwrap().unwrap();
        assert_eq!(g.status(date.id), crate::model::Status::Completed);

        s.set_checked(d, false).unwrap(); // unchecks d and c
        let g = s.get_graph(date.id).unwrap().unwrap();
        assert_eq!(g.status(d), crate::model::Status::Inactive);
        assert_eq!(g.status(date.id), crate::model::Status::InProgress); // b still done
    }

    #[test]
    fn date_node_auto_deleted_when_emptied() {
        let s = store();
        let a = s
            .create_child_of_date_node("2020-11-10", "only task")
            .unwrap();
        assert!(s.get_node_by_name("2020-11-10").unwrap().is_some());
        s.delete_node(a).unwrap();
        assert!(s.get_node_by_name("2020-11-10").unwrap().is_none());
    }

    #[test]
    fn scaled_date_name_task_is_not_auto_deleted() {
        let s = store();
        let root = s.create_node("2026", None).unwrap();
        let child = s.create_node("child", Some(root)).unwrap();
        s.delete_node(child).unwrap();
        assert!(s.get_node(root).unwrap().is_some());
    }

    #[test]
    fn scaled_date_name_task_can_be_a_child() {
        let s = store();
        let root = s.create_node("root", None).unwrap();
        let task = s.create_node("2026", Some(root)).unwrap();
        let week = s.create_node("2026-W03", Some(root)).unwrap();
        let g = s.full_graph().unwrap();
        assert!(!g.get(task).unwrap().is_date_root());
        assert!(!g.get(week).unwrap().is_date_root());
        assert_eq!(g.parents(task), &[root]);
        assert_eq!(g.parents(week), &[root]);
    }

    #[test]
    fn explicit_flexible_date_root_cannot_be_a_child() {
        let s = store();
        let task = s.create_node("task", None).unwrap();
        s.create_link_from_date_node("2026", task).unwrap();
        let date = s.get_node_by_name("2026").unwrap().unwrap();
        let other = s.create_node("other", None).unwrap();
        assert!(matches!(
            s.create_link(other, date.id),
            Err(StoreError::Link(LinkError::CannotUnrootDateNode))
        ));

        s.create_link_from_date_node("2026-01-15T14:30", task)
            .unwrap();
        let instant = s.get_node_by_name("2026-01-15T14:30").unwrap().unwrap();
        assert!(matches!(
            s.create_link(other, instant.id),
            Err(StoreError::Link(LinkError::CannotUnrootDateNode))
        ));
    }

    #[test]
    fn date_stats_project_week_and_deduplicate_instants() {
        let s = store();
        let meeting = s.create_node("meeting", None).unwrap();
        s.create_link_from_date_node("2026-W03", meeting).unwrap();
        s.create_link_from_date_node("2026-01-15", meeting).unwrap();
        s.create_link_from_date_node("2026-01-15T14:30", meeting)
            .unwrap();
        let stats = s.date_stats("2026-01-12", "2026-01-18").unwrap();
        assert_eq!(stats.len(), 7);
        assert!(stats.iter().all(|stat| stat.total == 1 && stat.open == 1));
        assert_eq!(stats[3].date, "2026-01-15");
    }

    #[test]
    fn date_stats_project_annual_category_range() {
        let s = store();
        let category = s.create_child_of_date_node("2026", "Vacances").unwrap();
        s.meta_set(&node_kind_key(category), NodeKind::Category.as_str())
            .unwrap();
        s.create_node("task", Some(category)).unwrap();
        let stats = s.date_stats("2026-01-01", "2026-01-03").unwrap();
        assert_eq!(stats.len(), 3);
        assert!(stats.iter().all(|stat| stat.total == 2 && stat.open == 2));
        let kinds = s.date_parent_kinds("2026-01-01", "2026-01-03").unwrap();
        assert!(
            kinds
                .iter()
                .all(|kind| kind.date_root && !kind.undated_root)
        );
    }

    #[test]
    fn empty_flexible_date_root_is_deleted_with_its_metadata() {
        let s = store();
        let task = s.create_child_of_date_node("2026-W03", "task").unwrap();
        let date = s.get_node_by_name("2026-W03").unwrap().unwrap();
        s.delete_node(task).unwrap();
        assert!(s.get_node(date.id).unwrap().is_none());
        assert_eq!(s.meta_get(&node_kind_key(date.id)).unwrap(), None);
    }

    #[test]
    fn link_validation() {
        let s = store();
        let a = s.create_node("a", None).unwrap();
        let b = s.create_node("b", None).unwrap();
        let c = s.create_node("c", None).unwrap();
        s.create_link(a, b).unwrap();
        s.create_link(b, c).unwrap();
        assert!(matches!(
            s.create_link(c, a),
            Err(StoreError::Link(LinkError::Cycle))
        ));
        let d = s.create_node("d", None).unwrap();
        s.create_link(a, d).unwrap();
        // a->b->c and a->d->c would be a diamond
        assert!(matches!(
            s.create_link(d, c),
            Err(StoreError::Link(LinkError::Diamond))
        ));
        // duplicate
        assert!(matches!(
            s.create_link(a, b),
            Err(StoreError::Link(LinkError::AlreadyExists))
        ));
        // cannot unroot date node
        let date = s.create_child_of_date_node("2020-11-10", "x").unwrap();
        let date_id = s.get_node_by_name("2020-11-10").unwrap().unwrap().id;
        assert!(matches!(
            s.create_link(date, date_id),
            Err(StoreError::Link(LinkError::CannotUnrootDateNode))
        ));
    }

    #[test]
    fn delete_recursive_keeps_multi_parent_nodes() {
        let s = store();
        let root = s.create_node("root", None).unwrap();
        let child = s.create_node("child", Some(root)).unwrap();
        let shared = s.create_node("shared", Some(child)).unwrap();
        let other = s.create_node("other", None).unwrap();
        s.create_link(other, shared).unwrap(); // shared has 2 parents

        let deleted = s.delete_node_recursive(root).unwrap();
        let ids: Vec<NodeId> = deleted.iter().map(|d| d.id).collect();
        assert!(ids.contains(&root) && ids.contains(&child));
        assert!(!ids.contains(&shared));
        assert!(s.get_node(shared).unwrap().is_some());
        // shared now rooted under `other` only
        let g = s.get_graph(other).unwrap().unwrap();
        assert_eq!(g.parents(shared), vec![other]);
    }

    #[test]
    fn delete_link_empties_date_node() {
        let s = store();
        let a = s.create_child_of_date_node("2020-11-10", "t").unwrap();
        let date_id = s.get_node_by_name("2020-11-10").unwrap().unwrap().id;
        s.delete_link(date_id, a).unwrap();
        assert!(s.get_node_by_name("2020-11-10").unwrap().is_none());
        assert!(s.get_node(a).unwrap().is_some()); // child survives as root
    }

    #[test]
    fn alias_unique() {
        let s = store();
        let a = s.create_node("a", None).unwrap();
        let b = s.create_node("b", None).unwrap();
        s.set_alias(a, Some("txt")).unwrap();
        assert!(matches!(
            s.set_alias(b, Some("txt")),
            Err(StoreError::AliasExists)
        ));
        s.set_alias(a, None).unwrap();
        assert!(s.get_node_by_alias("txt").unwrap().is_none());
    }

    #[test]
    fn create_tree_import() {
        let s = store();
        let spec = TreeSpec {
            name: "book".into(),
            children: vec![
                TreeSpec {
                    name: "ch1".into(),
                    children: vec![TreeSpec::new("read"), TreeSpec::new("ex")],
                },
                TreeSpec::new("ch2"),
            ],
        };
        let root = s.create_tree(&spec, None).unwrap();
        let g = s.get_graph(root).unwrap().unwrap();
        assert_eq!(g.descendant_ids(root).len(), 4);
        assert_eq!(spec.count(), 5);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests2 {
    use super::*;

    #[test]
    fn all_and_find() {
        let s = Store::open_in_memory().unwrap();
        let a = s.create_node("Buy milk", None).unwrap();
        let b = s.create_node("Buy bread", None).unwrap();
        s.create_node("Read book", Some(a)).unwrap();
        let all = s.all_nodes().unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].id, a.min(b));
        let found = s.find_nodes("buy").unwrap();
        assert_eq!(found.len(), 2);
        assert!(s.find_nodes("zzz").unwrap().is_empty());
    }

    #[test]
    fn move_node_link_basic() {
        let s = Store::open_in_memory().unwrap();
        let date = s.create_child_of_date_node("2020-11-10", "task").unwrap();
        let date_id = s.get_node_by_name("2020-11-10").unwrap().unwrap().id;
        let other = s.create_node("other", None).unwrap();
        s.move_node_link(date, date_id, other, None).unwrap();
        let g = s.get_graph(other).unwrap().unwrap();
        assert!(g.parents(date).contains(&other));
        assert!(!g.parents(date).contains(&date_id));
        // date node emptied -> auto-deleted
        assert!(s.get_node(date_id).unwrap().is_none());
    }

    #[test]
    fn move_node_link_to_date_and_cycle_rejected() {
        let s = Store::open_in_memory().unwrap();
        let a = s.create_node("a", None).unwrap();
        let b = s.create_node("b", Some(a)).unwrap();
        let c = s.create_node("c", Some(b)).unwrap();
        let r = s.create_node("r", None).unwrap();
        // moving b under its own descendant c (b->c still present) = cycle: rejected
        assert!(matches!(
            s.move_node_link(b, a, c, None),
            Err(StoreError::Link(LinkError::Cycle))
        ));
        // ...and nothing changed
        let g = s.get_graph(a).unwrap().unwrap();
        assert!(g.parents(b).contains(&a));
        assert!(g.parents(c).contains(&b));
        // move c from b to the unrelated root r: valid cross-parent move
        s.move_node_link(c, b, r, None).unwrap();
        let g = s.get_graph(r).unwrap().unwrap();
        assert_eq!(g.parents(c), vec![r]);
        // move to another date
        s.move_node_link(c, r, 0, Some("2020-11-11")).unwrap();
        let d2 = s.get_node_by_name("2020-11-11").unwrap().unwrap();
        let g = s.get_graph(d2.id).unwrap().unwrap();
        assert_eq!(g.parents(c), vec![d2.id]);
    }

    #[test]
    fn date_parent_kinds_date_then_cross_link_split() {
        let s = Store::open_in_memory().unwrap();
        let a = s.create_child_of_date_node("2020-11-10", "task").unwrap();
        let kinds = s.date_parent_kinds("2020-11-01", "2020-11-30").unwrap();
        assert_eq!(
            kinds,
            vec![DateParentKinds {
                date: "2020-11-10".to_string(),
                date_root: true,
                undated_root: false,
            }]
        );
        // cross-link the task under an undated root -> both kinds (split)
        let p = s.create_node("proj", None).unwrap();
        s.create_link(p, a).unwrap();
        let kinds = s.date_parent_kinds("2020-11-01", "2020-11-30").unwrap();
        assert_eq!(kinds.len(), 1);
        assert!(kinds[0].date_root && kinds[0].undated_root);
        // a second, plain date stays date-only
        s.create_child_of_date_node("2020-11-11", "other").unwrap();
        let kinds = s.date_parent_kinds("2020-11-01", "2020-11-30").unwrap();
        let k11 = kinds.iter().find(|k| k.date == "2020-11-11").unwrap();
        assert!(k11.date_root && !k11.undated_root);
    }

    #[test]
    fn move_node_link_within_same_tree_is_not_a_diamond() {
        // tatata -> toto, tatata -> titi ; moving titi under toto yields the
        // plain chain tatata -> toto -> titi (no diamond) and must be allowed.
        let s = Store::open_in_memory().unwrap();
        let a = s.create_node("tatata", None).unwrap();
        let b = s.create_node("toto", Some(a)).unwrap();
        let c = s.create_node("titi", Some(a)).unwrap();
        s.move_node_link(c, a, b, None).unwrap();
        let g = s.get_graph(a).unwrap().unwrap();
        assert_eq!(g.parents(c), vec![b]);
        assert_eq!(g.children(b), vec![c]);
        assert!(!g.has_diamond());
        assert!(!g.has_back_edge());
    }

    #[test]
    fn move_node_link_real_diamond_still_rejected() {
        // a->b, a->p->c and r->c (cross link, no diamond yet). Moving c
        // from r to b would make c reachable from a via both b and p:
        // a real diamond, still rejected.
        let s = Store::open_in_memory().unwrap();
        let a = s.create_node("a", None).unwrap();
        let b = s.create_node("b", Some(a)).unwrap();
        let p = s.create_node("p", Some(a)).unwrap();
        let c = s.create_node("c", Some(p)).unwrap();
        let r = s.create_node("r", None).unwrap();
        s.create_link(r, c).unwrap();
        assert!(matches!(
            s.move_node_link(c, r, b, None),
            Err(StoreError::Link(LinkError::Diamond))
        ));
        // nothing changed
        let g = s.get_graph(r).unwrap().unwrap();
        assert!(g.parents(c).contains(&r));
        assert!(g.parents(c).contains(&p));
    }

    #[test]
    fn move_node_link_to_own_descendant_still_cycle() {
        // a->b->c ; moving b under its own descendant c must stay a cycle.
        let s = Store::open_in_memory().unwrap();
        let a = s.create_node("a", None).unwrap();
        let b = s.create_node("b", Some(a)).unwrap();
        let c = s.create_node("c", Some(b)).unwrap();
        assert!(matches!(
            s.move_node_link(b, a, c, None),
            Err(StoreError::Link(LinkError::Cycle))
        ));
        let g = s.get_graph(a).unwrap().unwrap();
        assert!(g.parents(b).contains(&a));
    }

    #[test]
    fn backup_to_copies_db() {
        let s = Store::open_in_memory().unwrap();
        // in-memory can't be backed up to a file meaningfully via path? it can: source is memory, dest file
        s.create_node("hello", None).unwrap();
        let dir = std::env::temp_dir().join(format!("gritrs-backup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dest = dir.join("bak.db");
        s.backup_to(&dest).unwrap();
        let check = Connection::open(&dest).unwrap();
        let n: i64 = check
            .query_row("SELECT COUNT(*) FROM nodes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
        let v: i64 = check
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 2);
        std::fs::remove_dir_all(&dir).ok();
    }
}

/// Storage backend abstraction: everything `App` needs from a store, whatever the
/// underlying engine (SQLite today; flat file / PostgreSQL / MySQL plug in here).
///
/// The whole multitree is materialized as a [`Graph`] in memory; backends only
/// persist/serve it. Read-only stores reject writes with [`StoreError::ReadOnly`].
pub trait Storage {
    /// Path (or URL) of the underlying store.
    fn path(&self) -> &Path;
    /// Whether this store rejects writes.
    fn is_readonly(&self) -> bool;
    /// Backend name ("sqlite", "flat", ...).
    fn backend(&self) -> &'static str;
    /// Fetch a node row by id.
    fn get_node(&self, id: NodeId) -> Result<Option<NodeRow>, StoreError>;
    /// Fetch a node row by name.
    fn get_node_by_name(&self, name: &str) -> Result<Option<NodeRow>, StoreError>;
    /// Fetch a node row by alias.
    fn get_node_by_alias(&self, alias: &str) -> Result<Option<NodeRow>, StoreError>;
    /// All root node rows.
    fn get_roots(&self) -> Result<Vec<NodeRow>, StoreError>;
    /// Sub-graph rooted at `id` (id + descendants).
    fn get_graph(&self, id: NodeId) -> Result<Option<Graph>, StoreError>;
    /// Create a node, optionally under a parent.
    fn create_node(&self, name: &str, parent_id: Option<NodeId>) -> Result<NodeId, StoreError>;
    /// Create a node under a date node (created if needed).
    fn create_child_of_date_node(&self, date: &str, name: &str) -> Result<NodeId, StoreError>;
    /// Create a link origin -> dest.
    fn create_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError>;
    /// Create a link from a date node to dest.
    fn create_link_from_date_node(&self, date: &str, dest: NodeId) -> Result<(), StoreError>;
    /// Import a tree under an optional parent.
    fn create_tree(&self, spec: &TreeSpec, parent_id: Option<NodeId>)
    -> Result<NodeId, StoreError>;
    /// Import a tree under a date node.
    fn create_tree_as_child_of_date_node(
        &self,
        date: &str,
        spec: &TreeSpec,
    ) -> Result<NodeId, StoreError>;
    /// Mark node + descendants checked/unchecked, with backpropagation.
    fn set_checked(&self, id: NodeId, check: bool) -> Result<(), StoreError>;
    /// Rename a node.
    fn rename_node(&self, id: NodeId, name: &str) -> Result<(), StoreError>;
    /// Set/clear a node alias.
    fn set_alias(&self, id: NodeId, alias: Option<&str>) -> Result<(), StoreError>;
    /// Delete a node (and its now-empty date parents); returns removed rows.
    fn delete_node(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError>;
    /// Delete a node and its whole subtree.
    fn delete_node_recursive(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError>;
    /// All node rows.
    fn all_nodes(&self) -> Result<Vec<NodeRow>, StoreError>;
    /// The whole database as a single multitree.
    fn full_graph(&self) -> Result<Graph, StoreError>;
    /// Case-insensitive substring search on node names.
    fn find_nodes(&self, pattern: &str) -> Result<Vec<NodeRow>, StoreError>;
    /// Stable iCal UID of a node.
    fn get_node_uid(&self, id: NodeId) -> Result<Option<String>, StoreError>;
    /// Set/clear the stable UID of a node.
    fn set_node_uid(&self, id: NodeId, uid: Option<&str>) -> Result<(), StoreError>;
    /// Look up a node by its stable UID.
    fn get_node_by_uid(&self, uid: &str) -> Result<Option<NodeRow>, StoreError>;
    /// Read a metadata key.
    fn meta_get(&self, key: &str) -> Result<Option<String>, StoreError>;
    /// Write a metadata key.
    fn meta_set(&self, key: &str, value: &str) -> Result<(), StoreError>;
    /// Delete a metadata key (issue #62: orphan link-role cleanup).
    fn meta_delete(&self, key: &str) -> Result<(), StoreError>;
    /// Per-day completion stats in [from, to].
    fn date_stats(&self, from: &str, to: &str) -> Result<Vec<DateStat>, StoreError>;
    /// Parent kinds of date nodes in [from, to].
    fn date_parent_kinds(&self, from: &str, to: &str) -> Result<Vec<DateParentKinds>, StoreError>;
    /// Move the link origin->node to target->node (optionally via a date).
    fn move_node_link(
        &self,
        node: NodeId,
        origin: NodeId,
        target: NodeId,
        target_date: Option<&str>,
    ) -> Result<(), StoreError>;
    /// Hot-backup to `dest` (backend-specific; default = JSON export).
    fn backup_to(&self, dest: &Path) -> Result<(), StoreError>;
    /// Remove a link.
    fn delete_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError>;
    /// All metadata key/value pairs.
    fn meta_all(&self) -> Result<Vec<(String, String)>, StoreError>;
    /// Replace the whole content (used by `migrate` and flat-file load).
    fn replace_all(
        &self,
        g: &Graph,
        uids: &[(NodeId, String)],
        meta: &[(String, String)],
    ) -> Result<(), StoreError>;
}

impl Storage for Store {
    fn path(&self) -> &Path {
        self.path()
    }
    fn is_readonly(&self) -> bool {
        self.is_readonly()
    }
    fn backend(&self) -> &'static str {
        "sqlite"
    }
    fn get_node(&self, id: NodeId) -> Result<Option<NodeRow>, StoreError> {
        self.get_node(id)
    }
    fn get_node_by_name(&self, name: &str) -> Result<Option<NodeRow>, StoreError> {
        self.get_node_by_name(name)
    }
    fn get_node_by_alias(&self, alias: &str) -> Result<Option<NodeRow>, StoreError> {
        self.get_node_by_alias(alias)
    }
    fn get_roots(&self) -> Result<Vec<NodeRow>, StoreError> {
        self.get_roots()
    }
    fn get_graph(&self, id: NodeId) -> Result<Option<Graph>, StoreError> {
        self.get_graph(id)
    }
    fn create_node(&self, name: &str, parent_id: Option<NodeId>) -> Result<NodeId, StoreError> {
        self.create_node(name, parent_id)
    }
    fn create_child_of_date_node(&self, date: &str, name: &str) -> Result<NodeId, StoreError> {
        self.create_child_of_date_node(date, name)
    }
    fn create_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError> {
        self.create_link(origin, dest)
    }
    fn create_link_from_date_node(&self, date: &str, dest: NodeId) -> Result<(), StoreError> {
        self.create_link_from_date_node(date, dest)
    }
    fn create_tree(
        &self,
        spec: &TreeSpec,
        parent_id: Option<NodeId>,
    ) -> Result<NodeId, StoreError> {
        self.create_tree(spec, parent_id)
    }
    fn create_tree_as_child_of_date_node(
        &self,
        date: &str,
        spec: &TreeSpec,
    ) -> Result<NodeId, StoreError> {
        self.create_tree_as_child_of_date_node(date, spec)
    }
    fn set_checked(&self, id: NodeId, check: bool) -> Result<(), StoreError> {
        self.set_checked(id, check)
    }
    fn rename_node(&self, id: NodeId, name: &str) -> Result<(), StoreError> {
        self.rename_node(id, name)
    }
    fn set_alias(&self, id: NodeId, alias: Option<&str>) -> Result<(), StoreError> {
        self.set_alias(id, alias)
    }
    fn delete_node(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        self.delete_node(id)
    }
    fn delete_node_recursive(&self, id: NodeId) -> Result<Vec<NodeRow>, StoreError> {
        self.delete_node_recursive(id)
    }
    fn all_nodes(&self) -> Result<Vec<NodeRow>, StoreError> {
        self.all_nodes()
    }
    fn full_graph(&self) -> Result<Graph, StoreError> {
        self.full_graph()
    }
    fn find_nodes(&self, pattern: &str) -> Result<Vec<NodeRow>, StoreError> {
        self.find_nodes(pattern)
    }
    fn get_node_uid(&self, id: NodeId) -> Result<Option<String>, StoreError> {
        self.get_node_uid(id)
    }
    fn set_node_uid(&self, id: NodeId, uid: Option<&str>) -> Result<(), StoreError> {
        self.set_node_uid(id, uid)
    }
    fn get_node_by_uid(&self, uid: &str) -> Result<Option<NodeRow>, StoreError> {
        self.get_node_by_uid(uid)
    }
    fn meta_get(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.meta_get(key)
    }
    fn meta_set(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.meta_set(key, value)
    }
    fn meta_delete(&self, key: &str) -> Result<(), StoreError> {
        self.meta_delete(key)
    }
    fn date_stats(&self, from: &str, to: &str) -> Result<Vec<DateStat>, StoreError> {
        self.date_stats(from, to)
    }
    fn date_parent_kinds(&self, from: &str, to: &str) -> Result<Vec<DateParentKinds>, StoreError> {
        self.date_parent_kinds(from, to)
    }
    fn move_node_link(
        &self,
        node: NodeId,
        origin: NodeId,
        target: NodeId,
        target_date: Option<&str>,
    ) -> Result<(), StoreError> {
        self.move_node_link(node, origin, target, target_date)
    }
    fn backup_to(&self, dest: &Path) -> Result<(), StoreError> {
        self.backup_to(dest)
    }
    fn delete_link(&self, origin: NodeId, dest: NodeId) -> Result<(), StoreError> {
        self.delete_link(origin, dest)
    }
    fn meta_all(&self) -> Result<Vec<(String, String)>, StoreError> {
        self.meta_all()
    }
    fn replace_all(
        &self,
        g: &Graph,
        uids: &[(NodeId, String)],
        meta: &[(String, String)],
    ) -> Result<(), StoreError> {
        self.replace_all(g, uids, meta)
    }
}

impl Store {
    /// All metadata key/value pairs.
    pub fn meta_all(&self) -> Result<Vec<(String, String)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT key, value FROM meta ORDER BY key")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Replace the whole database content in one transaction.
    pub fn replace_all(
        &self,
        g: &Graph,
        uids: &[(NodeId, String)],
        meta: &[(String, String)],
    ) -> Result<(), StoreError> {
        self.ensure_writable()?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM links", [])?;
        tx.execute("DELETE FROM meta", [])?;
        tx.execute("DELETE FROM nodes", [])?;
        for n in g.nodes().values() {
            let uid = uids
                .iter()
                .find(|(id, _)| *id == n.id)
                .map(|(_, u)| u.clone());
            tx.execute(
                "INSERT INTO nodes (node_id, node_name, node_alias, node_created, node_completed, node_uid) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![n.id, n.name, n.alias, n.created, n.completed, uid],
            )?;
        }
        for id in g.all_ids() {
            for &c in g.children(id) {
                tx.execute(
                    "INSERT INTO links (origin_id, dest_id) VALUES (?1, ?2)",
                    rusqlite::params![id, c],
                )?;
            }
        }
        for (k, v) in meta {
            tx.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2)",
                rusqlite::params![k, v],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests_readonly {
    use super::*;

    /// Create a v1-schema database on disk (no node_uid, no meta, user_version=1).
    fn make_v1_db(path: &Path) {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(
            "CREATE TABLE nodes (
                node_id INTEGER PRIMARY KEY,
                node_name VARCHAR(100) NOT NULL,
                node_alias VARCHAR(100) DEFAULT NULL,
                node_created INTEGER NOT NULL DEFAULT (strftime('%s','now')),
                node_completed INTEGER DEFAULT NULL,
                UNIQUE(node_alias)
            );
            CREATE TABLE links (
                link_id INTEGER PRIMARY KEY,
                origin_id INTEGER NOT NULL,
                dest_id INTEGER NOT NULL,
                FOREIGN KEY (origin_id) REFERENCES nodes(node_id) ON DELETE CASCADE,
                FOREIGN KEY (dest_id) REFERENCES nodes(node_id) ON DELETE CASCADE,
                CHECK(origin_id != dest_id),
                UNIQUE(origin_id, dest_id)
            );
            INSERT INTO nodes (node_id, node_name) VALUES (1, 'root'), (2, 'child');
            INSERT INTO links (origin_id, dest_id) VALUES (1, 2);
            PRAGMA user_version = 1;",
        )
        .unwrap();
    }

    fn user_version(path: &Path) -> i64 {
        let conn = Connection::open(path).unwrap();
        conn.query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn readonly_opens_v1_without_touching_the_file() {
        let dir = std::env::temp_dir().join(format!("grit-ro-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("v1.db");
        make_v1_db(&db);
        assert_eq!(user_version(&db), 1);

        let store = Store::open_with(&db, OpenMode::ReadOnly).unwrap();
        assert!(store.is_readonly());
        // reads work, migrated in memory
        assert_eq!(store.get_node(1).unwrap().unwrap().name, "root");
        assert_eq!(store.full_graph().unwrap().all_ids(), vec![1, 2]);
        // the original file is untouched: still v1
        assert_eq!(user_version(&db), 1);
        // writes are rejected
        assert!(matches!(
            store.create_node("x", None),
            Err(StoreError::ReadOnly)
        ));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn readwrite_migrates_v1_in_place() {
        let dir = std::env::temp_dir().join(format!("grit-rw-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("v1.db");
        make_v1_db(&db);
        let store = Store::open_with(&db, OpenMode::ReadWrite).unwrap();
        assert!(!store.is_readonly());
        assert!(store.create_node("x", None).is_ok());
        assert_eq!(user_version(&db), 2); // migrated in place
        std::fs::remove_dir_all(&dir).ok();
    }
}
