//! Remote server storage backend (PostgreSQL / MySQL), feature-gated
//! (`postgres` / `mysql` cargo features of `grit-rs-core`).
//!
//! Implementation: an in-memory SQLite [`Store`] holds the live data (all store
//! logic reused), and every write is mirrored to the remote server as a full
//! snapshot inside one transaction (adequate for a personal task manager).
//! On open, the remote content is loaded into memory.
//!
//! The database URL is passed via `--db` (e.g. `postgres://user:pass@host/db`).
//! Live tests need a server; CI service containers are the remaining step
//! (milestone stockage-3).

#![cfg(any(feature = "postgres", feature = "mysql"))]

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sqlx::Row;

use crate::model::{Graph, Node, NodeId};
use crate::store::{Storage, Store, StoreError};

/// Connection pool: PostgreSQL or MySQL depending on the enabled feature.
#[derive(Clone)]
enum Pool {
    #[cfg(feature = "postgres")]
    Pg(sqlx::PgPool),
    #[cfg(feature = "mysql")]
    MySql(sqlx::MySqlPool),
}

impl Pool {
    fn is_pg(&self) -> bool {
        #[cfg(feature = "postgres")]
        {
            matches!(self, Pool::Pg(_))
        }
        #[cfg(not(feature = "postgres"))]
        {
            false
        }
    }
    /// Placeholder style: `$1` for PostgreSQL, `?` for MySQL.
    fn ph(&self, n: usize) -> String {
        if self.is_pg() {
            format!("${n}")
        } else {
            "?".to_string()
        }
    }
}

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime")
    })
    .block_on(f)
}

/// Remote (PostgreSQL/MySQL) storage backend.
pub struct RemoteStore {
    inner: Store,
    url: String,
    path: PathBuf,
    pool: Pool,
}

impl RemoteStore {
    /// Connect to the server at `url` and load the remote content into memory.
    pub fn connect(url: &str) -> Result<Self, StoreError> {
        let pool = if url.starts_with("postgres") {
            #[cfg(feature = "postgres")]
            {
                Pool::Pg(
                    block_on(sqlx::postgres::PgPoolOptions::new().connect(url)).map_err(|e| {
                        StoreError::Corrupt(format!("connect {}: {e}", redact_url(url)))
                    })?,
                )
            }
            #[cfg(not(feature = "postgres"))]
            {
                return Err(StoreError::UnsupportedBackend("postgres".to_string()));
            }
        } else {
            #[cfg(feature = "mysql")]
            {
                Pool::MySql(
                    block_on(sqlx::mysql::MySqlPoolOptions::new().connect(url)).map_err(|e| {
                        StoreError::Corrupt(format!("connect {}: {e}", redact_url(url)))
                    })?,
                )
            }
            #[cfg(not(feature = "mysql"))]
            {
                return Err(StoreError::UnsupportedBackend("mysql".to_string()));
            }
        };
        let inner = Store::open_in_memory()?;
        let store = RemoteStore {
            inner,
            url: url.to_string(),
            path: PathBuf::from(url),
            pool,
        };
        store.load_remote()?;
        Ok(store)
    }

    fn load_remote(&self) -> Result<(), StoreError> {
        let is_pg = self.pool.is_pg();
        block_on(async {
            let mut g = Graph::new();
            let mut uids = Vec::new();
            let meta: Vec<(String, String)> = match &self.pool {
                #[cfg(feature = "postgres")]
                Pool::Pg(p) => {
                    let rows = sqlx::query("SELECT node_id, node_name, node_alias, node_created, node_completed, node_uid FROM nodes ORDER BY node_id")
                        .fetch_all(p).await.map_err(sqlx_err)?;
                    for r in rows {
                        let id: i64 = r.get("node_id");
                        if let Some(u) = r.get::<Option<String>, _>("node_uid") {
                            uids.push((id, u));
                        }
                        g.add_node(node_from_pg_row(r, id));
                    }
                    let lrows =
                        sqlx::query("SELECT origin_id, dest_id FROM links ORDER BY link_id")
                            .fetch_all(p)
                            .await
                            .map_err(sqlx_err)?;
                    for r in lrows {
                        let o: i64 = r.get("origin_id");
                        let d: i64 = r.get("dest_id");
                        g.link(o, d).map_err(StoreError::Link)?;
                    }
                    let mrows = sqlx::query("SELECT key, value FROM meta ORDER BY key")
                        .fetch_all(p)
                        .await
                        .map_err(sqlx_err)?;
                    mrows
                        .into_iter()
                        .map(|r| (r.get("key"), r.get("value")))
                        .collect()
                }
                #[cfg(feature = "mysql")]
                Pool::MySql(p) => {
                    let rows = sqlx::query("SELECT node_id, node_name, node_alias, node_created, node_completed, node_uid FROM nodes ORDER BY node_id")
                        .fetch_all(p).await.map_err(sqlx_err)?;
                    for r in rows {
                        let id: i64 = r.get("node_id");
                        if let Some(u) = r.get::<Option<String>, _>("node_uid") {
                            uids.push((id, u));
                        }
                        g.add_node(node_from_mysql_row(r, id));
                    }
                    let lrows =
                        sqlx::query("SELECT origin_id, dest_id FROM links ORDER BY link_id")
                            .fetch_all(p)
                            .await
                            .map_err(sqlx_err)?;
                    for r in lrows {
                        let o: i64 = r.get("origin_id");
                        let d: i64 = r.get("dest_id");
                        g.link(o, d).map_err(StoreError::Link)?;
                    }
                    let mrows = sqlx::query("SELECT key, value FROM meta ORDER BY key")
                        .fetch_all(p)
                        .await
                        .map_err(sqlx_err)?;
                    mrows
                        .into_iter()
                        .map(|r| (r.get("key"), r.get("value")))
                        .collect()
                }
            };
            let _ = is_pg;
            self.inner.replace_all(&g, &uids, &meta)?;
            Ok(())
        })
    }

    /// Mirror the in-memory content to the remote server (full snapshot, one tx).
    fn save(&self) -> Result<(), StoreError> {
        let g = self.inner.full_graph()?;
        let uids: Vec<(NodeId, String)> = g
            .all_ids()
            .into_iter()
            .filter_map(|id| self.inner.get_node_uid(id).ok().flatten().map(|u| (id, u)))
            .collect();
        let meta = self.inner.meta_all()?;
        let ph = |n: usize| self.pool.ph(n);
        block_on(async {
            match &self.pool {
                #[cfg(feature = "postgres")]
                Pool::Pg(p) => {
                    let mut tx = p.begin().await.map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM links")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM meta")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM nodes")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    for n in g.nodes().values() {
                        let uid = uids
                            .iter()
                            .find(|(id, _)| *id == n.id)
                            .map(|(_, u)| u.clone());
                        sqlx::query(sqlx::AssertSqlSafe(format!("INSERT INTO nodes (node_id, node_name, node_alias, node_created, node_completed, node_uid) VALUES ({}, {}, {}, {}, {}, {})", ph(1), ph(2), ph(3), ph(4), ph(5), ph(6))))
                            .bind(n.id).bind(&n.name).bind(&n.alias).bind(n.created).bind(n.completed).bind(uid)
                            .execute(&mut *tx).await.map_err(sqlx_err)?;
                    }
                    for n in g.nodes().values() {
                        for &c in &n.children {
                            sqlx::query(sqlx::AssertSqlSafe(format!(
                                "INSERT INTO links (origin_id, dest_id) VALUES ({}, {})",
                                ph(1),
                                ph(2)
                            )))
                            .bind(n.id)
                            .bind(c)
                            .execute(&mut *tx)
                            .await
                            .map_err(sqlx_err)?;
                        }
                    }
                    for (k, v) in &meta {
                        sqlx::query(sqlx::AssertSqlSafe(format!(
                            "INSERT INTO meta (key, value) VALUES ({}, {})",
                            ph(1),
                            ph(2)
                        )))
                        .bind(k)
                        .bind(v)
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    }
                    tx.commit().await.map_err(sqlx_err)?;
                }
                #[cfg(feature = "mysql")]
                Pool::MySql(p) => {
                    let mut tx = p.begin().await.map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM links")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM meta")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    sqlx::query("DELETE FROM nodes")
                        .execute(&mut *tx)
                        .await
                        .map_err(sqlx_err)?;
                    for n in g.nodes().values() {
                        let uid = uids
                            .iter()
                            .find(|(id, _)| *id == n.id)
                            .map(|(_, u)| u.clone());
                        sqlx::query("INSERT INTO nodes (node_id, node_name, node_alias, node_created, node_completed, node_uid) VALUES (?, ?, ?, ?, ?, ?)")
                            .bind(n.id).bind(&n.name).bind(&n.alias).bind(n.created).bind(n.completed).bind(uid)
                            .execute(&mut *tx).await.map_err(sqlx_err)?;
                    }
                    for n in g.nodes().values() {
                        for &c in &n.children {
                            sqlx::query("INSERT INTO links (origin_id, dest_id) VALUES (?, ?)")
                                .bind(n.id)
                                .bind(c)
                                .execute(&mut *tx)
                                .await
                                .map_err(sqlx_err)?;
                        }
                    }
                    for (k, v) in &meta {
                        sqlx::query("INSERT INTO meta (key, value) VALUES (?, ?)")
                            .bind(k)
                            .bind(v)
                            .execute(&mut *tx)
                            .await
                            .map_err(sqlx_err)?;
                    }
                    tx.commit().await.map_err(sqlx_err)?;
                }
            }
            Ok(())
        })
    }
}

fn sqlx_err(e: sqlx::Error) -> StoreError {
    StoreError::Corrupt(format!("sqlx: {e}"))
}

#[cfg(feature = "postgres")]
fn node_from_pg_row(r: sqlx::postgres::PgRow, id: i64) -> Node {
    use sqlx::Row;
    Node {
        id,
        name: r.get("node_name"),
        alias: r.get("node_alias"),
        created: r.get("node_created"),
        completed: r.get("node_completed"),
        parents: Vec::new(),
        children: Vec::new(),
    }
}

#[cfg(feature = "mysql")]
fn node_from_mysql_row(r: sqlx::mysql::MySqlRow, id: i64) -> Node {
    use sqlx::Row;
    Node {
        id,
        name: r.get("node_name"),
        alias: r.get("node_alias"),
        created: r.get("node_created"),
        completed: r.get("node_completed"),
        parents: Vec::new(),
        children: Vec::new(),
    }
}

macro_rules! delegate {
    ($($fn_name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty),* $(,)?) => {
        $(fn $fn_name(&self, $($arg: $ty),*) -> $ret { self.inner.$fn_name($($arg),*) })*
    };
}

macro_rules! delegate_write {
    ($($fn_name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty),* $(,)?) => {
        $(fn $fn_name(&self, $($arg: $ty),*) -> $ret {
            let r = self.inner.$fn_name($($arg),*)?;
            self.save()?;
            Ok(r)
        })*
    };
}

impl Storage for RemoteStore {
    fn path(&self) -> &Path {
        &self.path
    }
    fn is_readonly(&self) -> bool {
        false
    }
    fn backend(&self) -> &'static str {
        if self.url.starts_with("postgres") {
            "postgres"
        } else {
            "mysql"
        }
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
        let g = self.inner.full_graph()?;
        let text = serde_json::to_string_pretty(&g)
            .map_err(|e| StoreError::Corrupt(format!("JSON encode: {e}")))?;
        std::fs::write(dest, text)?;
        Ok(())
    }
}

/// Create the server schema if missing (idempotent). Placeholder-free DDL.
pub fn ensure_remote_schema(url: &str) -> Result<(), StoreError> {
    block_on(async {
        #[cfg(feature = "postgres")]
        if url.starts_with("postgres") {
            let p = sqlx::postgres::PgPoolOptions::new()
                .connect(url)
                .await
                .map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS nodes (node_id BIGINT PRIMARY KEY, node_name VARCHAR(100) NOT NULL, node_alias VARCHAR(100) DEFAULT NULL, node_created BIGINT NOT NULL, node_completed BIGINT DEFAULT NULL, node_uid TEXT DEFAULT NULL)").execute(&p).await.map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS links (link_id BIGSERIAL PRIMARY KEY, origin_id BIGINT NOT NULL, dest_id BIGINT NOT NULL, UNIQUE (origin_id, dest_id))").execute(&p).await.map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS meta (key VARCHAR(100) PRIMARY KEY, value TEXT NOT NULL)").execute(&p).await.map_err(sqlx_err)?;
            return Ok(());
        }
        #[cfg(feature = "mysql")]
        if url.starts_with("mysql") {
            let p = sqlx::mysql::MySqlPoolOptions::new()
                .connect(url)
                .await
                .map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS nodes (node_id BIGINT PRIMARY KEY, node_name VARCHAR(100) NOT NULL, node_alias VARCHAR(100) DEFAULT NULL, node_created BIGINT NOT NULL, node_completed BIGINT DEFAULT NULL, node_uid TEXT DEFAULT NULL)").execute(&p).await.map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS links (link_id BIGINT AUTO_INCREMENT PRIMARY KEY, origin_id BIGINT NOT NULL, dest_id BIGINT NOT NULL, UNIQUE KEY uq_link (origin_id, dest_id))").execute(&p).await.map_err(sqlx_err)?;
            sqlx::query("CREATE TABLE IF NOT EXISTS meta (key VARCHAR(100) PRIMARY KEY, value TEXT NOT NULL)").execute(&p).await.map_err(sqlx_err)?;
            return Ok(());
        }
        #[allow(unreachable_code)]
        Err(StoreError::UnsupportedBackend(redact_url(url)))
    })
}

/// Masque les identifiants (`user:pass@`) d'une URL de connexion dans les
/// messages d'erreur : les mots de passe ne doivent pas fuiter dans les logs
/// ou le terminal. Garde le schéma et l'hôte, supprime tout jusqu'au dernier
/// `@` (un `@` présent dans le mot de passe est ainsi couvert).
fn redact_url(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let (scheme, rest) = url.split_at(scheme_end + 3);
        if let Some(at) = rest.rfind('@') {
            return format!("{scheme}{}", &rest[at + 1..]);
        }
    }
    url.to_string()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn redact_url_masque_les_identifiants() {
        assert_eq!(
            redact_url("postgres://user:secret@db.example.com:5432/grit"),
            "postgres://db.example.com:5432/grit"
        );
        assert_eq!(redact_url("mysql://u:p@ss@h/grit"), "mysql://h/grit");
        assert_eq!(redact_url("postgres://h/grit"), "postgres://h/grit");
        assert_eq!(redact_url("tasks.json"), "tasks.json");
        assert_eq!(redact_url(""), "");
    }
}
