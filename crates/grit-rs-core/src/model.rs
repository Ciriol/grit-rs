//! Multitree model — re-exported from the standalone [`mirt_core`] library
//! (MIRT: Multitree Is a Recursive Tree), with grit-rs-localized (Fluent)
//! validation and error messages kept at the app boundary.
//!
//! The local `validate_*` wrappers shadow the glob re-export on purpose: they
//! keep the localized messages defined in `locales/*.ftl`.

pub use mirt_core::model::*;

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
