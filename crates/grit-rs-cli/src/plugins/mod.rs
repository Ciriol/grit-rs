//! Registre des plugins CLI fournis par grit-rs-cli.

pub mod core;
pub mod ical;

use grit_rs_core::plugin::CliPlugin;

/// Tous les plugins CLI de ce crate (le plugin TUI est ajouté par le binaire).
pub fn all() -> Vec<Box<dyn CliPlugin>> {
    vec![Box::new(core::CoreCliPlugin), Box::new(ical::IcalCliPlugin)]
}
