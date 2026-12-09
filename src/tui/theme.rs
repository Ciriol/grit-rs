//! Palette truecolor (RGB) de la TUI, inspirée de Catppuccin Mocha.
//!
//! Toutes les couleurs du rendu TUI passent par ce module (`Color::Rgb`)
//! plutôt que par la palette 16 couleurs du terminal.

use ratatui::style::{Color, Style};

use crate::model::Status;

/// Fond général (badge des icônes en négatif).
pub const BASE: Color = Color::Rgb(0x1e, 0x1e, 0x2e);
/// Texte principal.
pub const TEXT: Color = Color::Rgb(0xcd, 0xd6, 0xf4);
/// Texte secondaire.
pub const SUBTEXT: Color = Color::Rgb(0xa6, 0xad, 0xc8);
/// Statut inactif `[ ]`.
pub const INACTIVE: Color = Color::Rgb(0x93, 0x99, 0xb2);
/// Atténué : hints, guides d'arbre, ids, jours hors mois.
pub const OVERLAY: Color = Color::Rgb(0x6c, 0x70, 0x86);
/// Fond de la ligne / cellule sélectionnée.
pub const SURFACE0: Color = Color::Rgb(0x31, 0x32, 0x44);
/// Bordures des panneaux non focalisés.
pub const SURFACE1: Color = Color::Rgb(0x45, 0x47, 0x5a);
/// Accent : bordure focalisée, panneau actif, checkbox `[*]`.
pub const BLUE: Color = Color::Rgb(0x89, 0xb4, 0xfa);
/// Logo, filtre et lien armé.
pub const MAUVE: Color = Color::Rgb(0xcb, 0xa6, 0xf7);
/// Aujourd'hui dans le calendrier.
pub const CYAN: Color = Color::Rgb(0x89, 0xdc, 0xeb);
/// Statut fait.
pub const GREEN: Color = Color::Rgb(0xa6, 0xe3, 0xa1);
/// Statut en cours, compteurs de tâches ouvertes.
pub const YELLOW: Color = Color::Rgb(0xf9, 0xe2, 0xaf);
/// Erreurs.
pub const RED: Color = Color::Rgb(0xf3, 0x8b, 0xa8);

// --- Icônes Nerd Font (plages privées) des titres de panneaux ---
/// Logo grit-rs (en-tête).
pub const ICON_LOGO: &str = "\u{f135}"; // fa-rocket
/// Panneau arbre.
pub const ICON_TREE: &str = "\u{f0e8}"; // fa-sitemap
/// Panneau calendrier et sélecteur de dates.
pub const ICON_CALENDAR: &str = "\u{f073}"; // fa-calendar
/// Panneau agenda.
pub const ICON_AGENDA: &str = "\u{f03a}"; // fa-list
/// Panneau stat.
pub const ICON_STAT: &str = "\u{f080}"; // fa-chart-bar
/// Vue graphe.
pub const ICON_GRAPH: &str = "\u{f1e0}"; // fa-share-alt
/// Palette de commandes.
pub const ICON_PALETTE: &str = "\u{f002}"; // fa-search
/// Aide.
pub const ICON_HELP: &str = "\u{f059}"; // fa-question-circle
/// Confirmation.
pub const ICON_CONFIRM: &str = "\u{f071}"; // fa-exclamation-triangle

/// Style atténué (gris) pour hints, guides, ids, jours hors mois.
pub fn dim() -> Style {
    Style::default().fg(OVERLAY)
}

/// Style d'une checkbox / d'un statut.
pub fn status_style(s: Status) -> Style {
    match s {
        Status::Completed => Style::default().fg(GREEN),
        Status::InProgress => Style::default().fg(YELLOW),
        Status::Inactive => Style::default().fg(INACTIVE),
    }
}
