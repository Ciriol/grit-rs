//! Gestion des touches clavier, découpée par mode d'affichage.
//!
//! `handle_key` aiguille vers le handler du mode courant ; chaque handler
//! vit dans son fichier pour isoler les conflits git par fonctionnalité.

mod agenda;
mod calendar;
mod dates;
mod graph;
mod normal;
mod overlays;
mod palette;
mod settings;
mod tree;

use crossterm::event::KeyEvent;

use crate::state::{Mode, Tui};

/// Returns true when the user asked to quit.
pub(crate) fn handle_key(tui: &mut Tui, key: KeyEvent) -> bool {
    match &mut tui.mode {
        Mode::Input(_) => overlays::handle_input(tui, key),
        Mode::Confirm(_) => overlays::handle_confirm(tui, key),
        Mode::Help => overlays::handle_help(tui, key),
        Mode::Settings { .. } => settings::handle_settings(tui, key),
        Mode::Dates { .. } => dates::handle_dates(tui, key),
        Mode::Palette { .. } => palette::handle_palette(tui, key),
        Mode::Graph { .. } => graph::handle_graph(tui, key),
        Mode::Normal => normal::handle_normal(tui, key),
    }
}
