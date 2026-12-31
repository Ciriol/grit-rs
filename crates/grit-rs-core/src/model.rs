//! Multitree model — re-exported from the standalone [`mirt_core`] library
//! (MIRT: Multitree Is a Recursive Tree), with grit-rs-localized (Fluent)
//! validation and error messages kept at the app boundary.
//!
//! The local `validate_*` wrappers shadow the glob re-export on purpose: they
//! keep the localized messages defined in `locales/*.ftl`.

pub use mirt_core::model::*;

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
pub type Graph = mirt_core::Graph<mirt_core::DateRooted<mirt_core::Multitree>>;

/// Whether `id` is a grit date root: a strict day name **and** no parent.
///
/// This preserves the old `Node::is_date_node()` semantics explicitly now
/// that mirt-core 0.18 moved adjacency out of the payload.
pub fn is_date_node(g: &Graph, id: NodeId) -> bool {
    g.get(id).is_some_and(|n| is_date_name(&n.name)) && g.parents(id).is_empty()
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

/// Role of a link between a date root and a task (issue #62): a task is
/// « declared » on day X and « due » on day Y (X ≤ Y), and appears in every
/// day of the interval [X, Y].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkRole {
    /// The date the task was declared on (`add -p <date>`).
    Declared,
    /// The due date of the task (`link <date> <task>` by default).
    Due,
}

impl LinkRole {
    /// Stable string stored in the `meta` table.
    pub fn as_str(&self) -> &'static str {
        match self {
            LinkRole::Declared => "declared",
            LinkRole::Due => "due",
        }
    }

    /// Parse a stored / CLI role string.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "declared" => Some(LinkRole::Declared),
            "due" => Some(LinkRole::Due),
            _ => None,
        }
    }

    /// Locale key of the human label (« déclarée » / « échéance »).
    pub fn label_key(&self) -> &'static str {
        match self {
            LinkRole::Declared => "role-declared",
            LinkRole::Due => "role-due",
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
