//! grit-rs-core — domaine + persistance + services de grit-rs.
//!
//! Ce crate ne dépend d'aucune interface : il expose le modèle multitree
//! ([`model`]), le stockage SQLite ([`store`]), la logique métier ([`app`]),
//! l'i18n ([`i18n`]), les sorties texte/graphe ([`text`], [`graphviz`]) et
//! l'iCal ([`ical`]), plus le contrat des plugins ([`plugin`]). Les interfaces
//! (TUI, commandes CLI) vivent dans des crates séparées et ne dépendent que
//! de ce core.

pub mod app;
pub mod config;
pub mod date;
pub mod flatfile;
pub mod graphviz;
pub mod gtui;
pub mod holidays;
pub mod i18n;
pub mod ical;
pub mod model;
pub mod plugin;
pub mod random;
#[cfg(any(feature = "postgres", feature = "mysql"))]
pub mod remote;
pub mod store;
pub mod text;
