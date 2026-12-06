//! grit-rs — a multitree-based personal task manager.
//!
//! Rust port of <https://github.com/climech/grit> (Go), with an interactive
//! TUI on top of a CLI compatible with the original. The SQLite storage
//! schema is identical to the upstream `graph.db`, so databases are
//! interchangeable.

pub mod app;
pub mod cli;
pub mod graphviz;
pub mod i18n;
pub mod ical;
pub mod model;
pub mod store;
pub mod text;
pub mod tui;
