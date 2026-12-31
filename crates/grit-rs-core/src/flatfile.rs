//! Flat-file storage backend: the whole multitree persisted as a single JSON file
//! (e.g. `~/.config/grit/tasks.json`), versionable with git.
//!
//! Implementation: an in-memory SQLite [`Store`] holds the live data (so all the
//! existing store logic is reused unchanged), and every write is snapshotted to
//! the JSON file (atomic write-temp-then-rename). Read-only mode loads the file
//! into memory and never writes back.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{Graph, Node, NodeId};
use crate::store::{OpenMode, Storage, Store, StoreError};

/// On-disk JSON document of a flat-file store.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct FlatDoc {
    version: u32,
    nodes: Vec<Node>,
    links: Vec<(NodeId, NodeId)>,
    uids: Vec<(NodeId, String)>,
    meta: Vec<(String, String)>,
}

/// Flat-file (JSON) storage backend.
pub struct FlatFileStore {
    inner: Store,
    path: PathBuf,
    readonly: bool,
}

impl FlatFileStore {
    /// Open (or create) the JSON file at `path`.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::open_with(path, OpenMode::ReadWrite)
    }

    /// Open with the given mode: ReadOnly never writes the file back.
    pub fn open_with(path: &Path, mode: OpenMode) -> Result<Self, StoreError> {
        let readonly = mode == OpenMode::ReadOnly;
        let inner = Store::open_in_memory()?;
        if path.exists() {
            let text = std::fs::read_to_string(path)?;
            let doc: FlatDoc = serde_json::from_str(&text)
                .map_err(|e| StoreError::Corrupt(format!("invalid JSON store: {e}")))?;
            let mut g = Graph::new();
            for n in &doc.nodes {
                g.add_node(n.clone());
            }
            for (o, d) in &doc.links {
                g.link(*o, *d).map_err(StoreError::Link)?;
            }
            inner.replace_all(&g, &doc.uids, &doc.meta)?;
        }
        Ok(FlatFileStore {
            inner,
            path: path.to_path_buf(),
            readonly,
        })
    }

    fn ensure_writable(&self) -> Result<(), StoreError> {
        if self.readonly {
            return Err(StoreError::ReadOnly);
        }
        Ok(())
    }

    /// Snapshot the in-memory store to the JSON file (atomic rename).
    fn save(&self) -> Result<(), StoreError> {
        if self.readonly {
            return Ok(());
        }
        let g = self.inner.full_graph()?;
        let uids: Vec<(NodeId, String)> = g
            .all_ids()
            .into_iter()
            .filter_map(|id| self.inner.get_node_uid(id).ok().flatten().map(|u| (id, u)))
            .collect();
        let doc = FlatDoc {
            version: 1,
            nodes: g.nodes().values().cloned().collect(),
            links: g
                .all_ids()
                .into_iter()
                .flat_map(|id| g.children(id).iter().map(|&c| (id, c)).collect::<Vec<_>>())
                .collect(),
            uids,
            meta: self.inner.meta_all()?,
        };
        let text = serde_json::to_string_pretty(&doc)
            .map_err(|e| StoreError::Corrupt(format!("JSON encode: {e}")))?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

/// Delegate a read-only method to the inner store.
macro_rules! delegate {
    ($($fn_name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty),* $(,)?) => {
        $(fn $fn_name(&self, $($arg: $ty),*) -> $ret { self.inner.$fn_name($($arg),*) })*
    };
}

/// Delegate a write method: run on the inner store, then snapshot to disk.
macro_rules! delegate_write {
    ($($fn_name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty),* $(,)?) => {
        $(fn $fn_name(&self, $($arg: $ty),*) -> $ret {
            self.ensure_writable()?;
            let r = self.inner.$fn_name($($arg),*)?;
            self.save()?;
            Ok(r)
        })*
    };
}

impl Storage for FlatFileStore {
    fn path(&self) -> &Path {
        &self.path
    }
    fn is_readonly(&self) -> bool {
        self.readonly
    }
    fn backend(&self) -> &'static str {
        "flat"
    }

    delegate! {
        get_node(id: NodeId) -> Result<Option<crate::store::NodeRow>, StoreError>,
        get_node_by_name(name: &str) -> Result<Option<crate::store::NodeRow>, StoreError>,
        get_node_by_alias(alias: &str) -> Result<Option<crate::store::NodeRow>, StoreError>,
        get_roots() -> Result<Vec<crate::store::NodeRow>, StoreError>,
        get_graph(id: NodeId) -> Result<Option<Graph>, StoreError>,
        all_nodes() -> Result<Vec<crate::store::NodeRow>, StoreError>,
        full_graph() -> Result<Graph, StoreError>,
        find_nodes(pattern: &str) -> Result<Vec<crate::store::NodeRow>, StoreError>,
        get_node_uid(id: NodeId) -> Result<Option<String>, StoreError>,
        get_node_by_uid(uid: &str) -> Result<Option<crate::store::NodeRow>, StoreError>,
        meta_get(key: &str) -> Result<Option<String>, StoreError>,
        meta_all() -> Result<Vec<(String, String)>, StoreError>,
        date_stats(from: &str, to: &str) -> Result<Vec<crate::store::DateStat>, StoreError>,
        date_parent_kinds(from: &str, to: &str) -> Result<Vec<crate::store::DateParentKinds>, StoreError>,
    }

    delegate_write! {
        create_node(name: &str, parent_id: Option<NodeId>) -> Result<NodeId, StoreError>,
        create_child_of_date_node(date: &str, name: &str) -> Result<NodeId, StoreError>,
        create_link(origin: NodeId, dest: NodeId) -> Result<(), StoreError>,
        create_link_from_date_node(date: &str, dest: NodeId) -> Result<(), StoreError>,
        create_tree(spec: &crate::model::TreeSpec, parent_id: Option<NodeId>) -> Result<NodeId, StoreError>,
        create_tree_as_child_of_date_node(date: &str, spec: &crate::model::TreeSpec) -> Result<NodeId, StoreError>,
        set_checked(id: NodeId, check: bool) -> Result<(), StoreError>,
        rename_node(id: NodeId, name: &str) -> Result<(), StoreError>,
        set_alias(id: NodeId, alias: Option<&str>) -> Result<(), StoreError>,
        delete_node(id: NodeId) -> Result<Vec<crate::store::NodeRow>, StoreError>,
        delete_node_recursive(id: NodeId) -> Result<Vec<crate::store::NodeRow>, StoreError>,
        set_node_uid(id: NodeId, uid: Option<&str>) -> Result<(), StoreError>,
        meta_set(key: &str, value: &str) -> Result<(), StoreError>,
        meta_delete(key: &str) -> Result<(), StoreError>,
        move_node_link(node: NodeId, origin: NodeId, target: NodeId, target_date: Option<&str>) -> Result<(), StoreError>,
        delete_link(origin: NodeId, dest: NodeId) -> Result<(), StoreError>,
        replace_all(g: &Graph, uids: &[(NodeId, String)], meta: &[(String, String)]) -> Result<(), StoreError>,
    }

    fn backup_to(&self, dest: &Path) -> Result<(), StoreError> {
        // default trait behaviour for non-SQLite backends: JSON export
        std::fs::copy(&self.path, dest)?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::store::OpenMode;

    #[test]
    fn flat_roundtrip_and_readonly() {
        let dir = std::env::temp_dir().join(format!("grit-flat-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("tasks.json");

        // write via flat store
        let store = FlatFileStore::open(&f).unwrap();
        let id = store.create_node("racine", None).unwrap();
        store.create_node("enfant", Some(id)).unwrap();
        store.meta_set("theme", "dark").unwrap();
        assert!(f.exists());

        // reload: data persisted
        let store2 = FlatFileStore::open(&f).unwrap();
        assert_eq!(store2.full_graph().unwrap().all_ids().len(), 2);
        assert_eq!(store2.meta_get("theme").unwrap().as_deref(), Some("dark"));

        // readonly: writes rejected, file untouched
        let before = std::fs::read_to_string(&f).unwrap();
        let ro = FlatFileStore::open_with(&f, OpenMode::ReadOnly).unwrap();
        assert!(ro.is_readonly());
        assert!(matches!(
            ro.create_node("x", None),
            Err(StoreError::ReadOnly)
        ));
        assert_eq!(std::fs::read_to_string(&f).unwrap(), before);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn flat_loads_legacy_node_payload() {
        let dir = std::env::temp_dir().join(format!("grit-flat-legacy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("tasks.json");
        std::fs::write(
            &f,
            r#"{
  "version": 1,
  "nodes": [
    {"id": 1, "name": "root", "alias": null, "created": 0, "completed": null, "parents": [], "children": [2]},
    {"id": 2, "name": "child", "alias": null, "created": 0, "completed": null, "parents": [1], "children": []}
  ],
  "links": [[1, 2]],
  "uids": [],
  "meta": []
}"#,
        )
        .unwrap();
        let store = FlatFileStore::open(&f).unwrap();
        let graph = store.full_graph().unwrap();
        assert_eq!(graph.children(1), &[2]);
        assert_eq!(graph.parents(2), &[1]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn flat_roundtrip_preserves_explicit_flexible_date_roots() {
        let dir = std::env::temp_dir().join(format!("grit-flat-flex-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("tasks.json");
        let store = FlatFileStore::open(&file).unwrap();
        let task = store.create_node("task", None).unwrap();
        store.create_link_from_date_node("2026-W03", task).unwrap();
        store
            .create_link_from_date_node("2026-01-15T14:30", task)
            .unwrap();
        let root = store.create_node("root", None).unwrap();
        let ordinary = store.create_node("2026", Some(root)).unwrap();
        drop(store);

        let store = FlatFileStore::open(&file).unwrap();
        let week = store.get_node_by_name("2026-W03").unwrap().unwrap();
        let instant = store.get_node_by_name("2026-01-15T14:30").unwrap().unwrap();
        let graph = store.full_graph().unwrap();
        assert!(graph.get(week.id).unwrap().is_date_root());
        assert!(graph.get(instant.id).unwrap().is_date_root());
        assert!(!graph.get(ordinary).unwrap().is_date_root());
        let other = store.create_node("other", None).unwrap();
        assert!(matches!(
            store.create_link(other, week.id),
            Err(StoreError::Link(
                crate::model::LinkError::CannotUnrootDateNode
            ))
        ));
        let stats = store.date_stats("2026-01-12", "2026-01-18").unwrap();
        assert_eq!(stats.len(), 7);
        assert!(stats.iter().all(|stat| stat.total == 1));
        std::fs::remove_dir_all(&dir).ok();
    }
}
