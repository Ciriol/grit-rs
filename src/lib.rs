//! grit-rs — shim de compatibilité : ré-exporte les crates internes du
//! workspace (le binaire réel est `src/main.rs`, racine de composition).

pub use grit_cli as cli;
pub use grit_core::*;
pub use grit_tui as tui;
