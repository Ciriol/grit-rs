//! Multitree model — re-exported from the standalone [`mirt_core`] library
//! (MIRT: Multitree Is a Recursive Tree), with grit-rs-localized (Fluent)
//! validation and error messages kept at the app boundary.
//!
//! The local `validate_*` wrappers shadow the glob re-export on purpose: they
//! keep the localized messages defined in `locales/*.ftl`.

pub use mirt_core::model::*;

/// grit-rs graph type: a multitree with the **date-rooted** rule (a date node
/// can never become a child). Since mirt-core 0.5, that rule is opt-in via the
/// [`mirt_core::DateRooted`] combinator, so we shadow the glob re-export with
/// this concrete alias — like the local `validate_*` wrappers below.
pub type Graph = mirt_core::Graph<mirt_core::DateRooted<mirt_core::Multitree>>;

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
