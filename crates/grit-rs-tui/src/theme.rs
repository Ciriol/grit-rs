//! Thèmes de la TUI : palettes RGB sélectionnables (meta `theme`, env
//! `GRIT_THEME`), thème courant global (thread-local, la TUI est mono-thread).
//!
//! Toutes les couleurs du rendu passent par les accesseurs `theme::BLUE()`
//! etc. (et non des constantes) pour suivre le thème courant. Les icônes
//! `ICON_*` restent des constantes Nerd Font (fallback ASCII = chantier à part).

// Les accesseurs gardent les anciens noms de constantes en majuscules.
#![allow(non_snake_case)]

use std::cell::RefCell;

use ratatui::style::{Color, Style};

use grit_rs_core::model::Status;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

/// Palette d'un thème. Les noms de champs correspondent aux anciens
/// constantes (BASE, TEXT, …) en minuscules.
pub struct Theme {
    /// ? (see source).
    pub base: Color,
    /// ? (see source).
    pub text: Color,
    /// ? (see source).
    pub subtext: Color,
    /// ? (see source).
    pub inactive: Color,
    /// ? (see source).
    pub overlay: Color,
    /// ? (see source).
    pub surface0: Color,
    /// ? (see source).
    pub surface1: Color,
    /// ? (see source).
    pub blue: Color,
    /// ? (see source).
    pub mauve: Color,
    /// ? (see source).
    pub cyan: Color,
    /// ? (see source).
    pub green: Color,
    /// ? (see source).
    pub yellow: Color,
    /// ? (see source).
    pub red: Color,
    /// ? (see source).
    pub date_root: Color,
    /// ? (see source).
    pub undated_root: Color,
}

/// Thème par défaut (Catppuccin Mocha — la palette historique de grit-rs).
pub const DEFAULT_THEME: &str = "mocha";

/// Registre des thèmes : `(nom, palette)`. Le premier est le défaut.
pub const THEMES: &[(&str, Theme)] = &[
    (
        "mocha",
        Theme {
            base: rgb(0x1e, 0x1e, 0x2e),
            text: rgb(0xcd, 0xd6, 0xf4),
            subtext: rgb(0xa6, 0xad, 0xc8),
            inactive: rgb(0x93, 0x99, 0xb2),
            overlay: rgb(0x6c, 0x70, 0x86),
            surface0: rgb(0x31, 0x32, 0x44),
            surface1: rgb(0x45, 0x47, 0x5a),
            blue: rgb(0x89, 0xb4, 0xfa),
            mauve: rgb(0xcb, 0xa6, 0xf7),
            cyan: rgb(0x89, 0xdc, 0xeb),
            green: rgb(0xa6, 0xe3, 0xa1),
            yellow: rgb(0xf9, 0xe2, 0xaf),
            date_root: rgb(0x89, 0xdc, 0xeb),
            undated_root: rgb(0xcb, 0xa6, 0xf7),
            red: rgb(0xf3, 0x8b, 0xa8),
        },
    ),
    (
        "tokyo-night",
        Theme {
            base: rgb(0x1a, 0x1b, 0x26),
            text: rgb(0xc0, 0xca, 0xf5),
            subtext: rgb(0xa9, 0xb1, 0xd6),
            inactive: rgb(0x78, 0x7c, 0x99),
            overlay: rgb(0x56, 0x5f, 0x89),
            surface0: rgb(0x29, 0x2e, 0x42),
            surface1: rgb(0x41, 0x48, 0x68),
            blue: rgb(0x7a, 0xa2, 0xf7),
            mauve: rgb(0xbb, 0x9a, 0xf7),
            cyan: rgb(0x7d, 0xcf, 0xff),
            green: rgb(0x9e, 0xce, 0x6a),
            yellow: rgb(0xe0, 0xaf, 0x68),
            date_root: rgb(0x7d, 0xcf, 0xff),
            undated_root: rgb(0xbb, 0x9a, 0xf7),
            red: rgb(0xf7, 0x76, 0x8e),
        },
    ),
    (
        "nord",
        Theme {
            base: rgb(0x2e, 0x34, 0x40),
            text: rgb(0xe5, 0xe9, 0xf0),
            subtext: rgb(0xd8, 0xde, 0xe9),
            inactive: rgb(0x61, 0x6e, 0x88),
            overlay: rgb(0x4c, 0x56, 0x6a),
            surface0: rgb(0x3b, 0x42, 0x52),
            surface1: rgb(0x43, 0x4c, 0x5e),
            blue: rgb(0x88, 0xc0, 0xd0),
            mauve: rgb(0xb4, 0x8e, 0xad),
            cyan: rgb(0x8f, 0xbc, 0xbb),
            green: rgb(0xa3, 0xbe, 0x8c),
            yellow: rgb(0xeb, 0xcb, 0x8b),
            date_root: rgb(0x8f, 0xbc, 0xbb),
            undated_root: rgb(0xb4, 0x8e, 0xad),
            red: rgb(0xbf, 0x61, 0x6a),
        },
    ),
    (
        "dracula",
        Theme {
            base: rgb(0x28, 0x2a, 0x36),
            text: rgb(0xf8, 0xf8, 0xf2),
            subtext: rgb(0x8b, 0x93, 0xc9),
            inactive: rgb(0x62, 0x72, 0xa4),
            overlay: rgb(0x56, 0x5a, 0x7e),
            surface0: rgb(0x44, 0x47, 0x5a),
            surface1: rgb(0x62, 0x72, 0xa4),
            blue: rgb(0x82, 0xaa, 0xff),
            mauve: rgb(0xbd, 0x93, 0xf9),
            cyan: rgb(0x8b, 0xe9, 0xfd),
            green: rgb(0x50, 0xfa, 0x7b),
            yellow: rgb(0xf1, 0xfa, 0x8c),
            date_root: rgb(0x8b, 0xe9, 0xfd),
            undated_root: rgb(0xbd, 0x93, 0xf9),
            red: rgb(0xff, 0x55, 0x55),
        },
    ),
    (
        "latte",
        Theme {
            base: rgb(0xef, 0xf1, 0xf5),
            text: rgb(0x4c, 0x4f, 0x69),
            subtext: rgb(0x6c, 0x6f, 0x85),
            inactive: rgb(0x7c, 0x7f, 0x93),
            overlay: rgb(0x8c, 0x8f, 0xa1),
            surface0: rgb(0xcc, 0xd0, 0xda),
            surface1: rgb(0xbc, 0xc0, 0xcc),
            blue: rgb(0x1e, 0x66, 0xf5),
            mauve: rgb(0x88, 0x39, 0xef),
            cyan: rgb(0x17, 0x92, 0x99),
            green: rgb(0x40, 0xa0, 0x2b),
            yellow: rgb(0xdf, 0x8e, 0x1d),
            date_root: rgb(0x17, 0x92, 0x99),
            undated_root: rgb(0x88, 0x39, 0xef),
            red: rgb(0xd2, 0x0f, 0x39),
        },
    ),
    (
        "rose-pine-dawn",
        Theme {
            base: rgb(0xfa, 0xf4, 0xed),
            text: rgb(0x57, 0x52, 0x79),
            subtext: rgb(0x79, 0x75, 0x93),
            inactive: rgb(0x98, 0x93, 0xa5),
            overlay: rgb(0x98, 0x93, 0xa5),
            surface0: rgb(0xf2, 0xe9, 0xe1),
            surface1: rgb(0xdf, 0xd4, 0xc3),
            blue: rgb(0x28, 0x69, 0x83),
            mauve: rgb(0x90, 0x7a, 0xa9),
            cyan: rgb(0x56, 0x94, 0x9f),
            green: rgb(0x5a, 0x7d, 0x5a),
            yellow: rgb(0xea, 0x9d, 0x34),
            date_root: rgb(0x56, 0x94, 0x9f),
            undated_root: rgb(0x90, 0x7a, 0xa9),
            red: rgb(0xb4, 0x63, 0x7a),
        },
    ),
];

/// Noms des thèmes disponibles, dans l'ordre du cycle.
pub fn theme_names() -> impl Iterator<Item = &'static str> {
    THEMES.iter().map(|(n, _)| *n)
}

/// Palette d'un thème par son nom.
pub fn lookup(name: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|(n, _)| *n == name).map(|(_, t)| t)
}

/// Nom de thème effectif : `env` (GRIT_THEME) > `meta` (meta `theme`) > défaut.
/// Une valeur inconnue retombe sur le défaut.
pub fn resolve(env: Option<&str>, meta: Option<&str>) -> &'static str {
    for v in [env, meta].into_iter().flatten() {
        let v = v.trim();
        if !v.is_empty() && lookup(v).is_some() {
            return THEMES
                .iter()
                .find(|(n, _)| *n == v)
                .expect("lookup succeeded")
                .0;
        }
    }
    DEFAULT_THEME
}

thread_local! {
    static CURRENT: RefCell<&'static Theme> = const { RefCell::new(&THEMES[0].1) };
}

/// Thème courant (défaut si jamais initialisé).
pub fn current() -> &'static Theme {
    CURRENT.with(|c| *c.borrow())
}

/// Nom du thème courant.
pub fn current_name() -> &'static str {
    THEMES
        .iter()
        .find(|(_, t)| std::ptr::eq(t, current()))
        .map(|(n, _)| *n)
        .unwrap_or(DEFAULT_THEME)
}

/// Change le thème courant (nom inconnu = no-op, renvoie false).
pub fn set_current(name: &str) -> bool {
    match lookup(name) {
        Some(t) => {
            CURRENT.with(|c| *c.borrow_mut() = t);
            true
        }
        None => false,
    }
}

/// Initialise le thème courant depuis l'env puis la meta (voir [`resolve`]).
pub fn init(env: Option<&str>, meta: Option<&str>) {
    set_current(resolve(env, meta));
}

// --- Acccesseurs de couleurs (remplacent les anciennes constantes) ---

/// Fond général (badge des icônes en négatif).
pub fn BASE() -> Color {
    current().base
}
/// Texte principal.
pub fn TEXT() -> Color {
    current().text
}
/// Texte secondaire.
pub fn SUBTEXT() -> Color {
    current().subtext
}
/// Statut inactif `[ ]`.
pub fn INACTIVE() -> Color {
    current().inactive
}
/// Atténué : hints, guides d'arbre, ids, jours hors mois.
pub fn OVERLAY() -> Color {
    current().overlay
}
/// Fond de la ligne / cellule sélectionnée.
pub fn SURFACE0() -> Color {
    current().surface0
}
/// Bordures des panneaux non focalisés.
pub fn SURFACE1() -> Color {
    current().surface1
}
/// Accent : bordure focalisée, panneau actif, checkbox `[*]`.
pub fn BLUE() -> Color {
    current().blue
}
/// Logo, filtre et lien armé.
pub fn MAUVE() -> Color {
    current().mauve
}
/// Aujourd'hui dans le calendrier.
pub fn CYAN() -> Color {
    current().cyan
}
/// Statut fait.
pub fn GREEN() -> Color {
    current().green
}
/// Statut en cours, compteurs de tâches ouvertes.
pub fn YELLOW() -> Color {
    current().yellow
}
/// Erreurs.
pub fn RED() -> Color {
    current().red
}
/// Racines « date » (nœuds racine nommés YYYY-MM-DD) : lignes agenda et carrés
/// de jours dont les tâches sont sous une racine date.
pub fn DATE_ROOT() -> Color {
    current().date_root
}
/// Racines sans date : section « racines sans date » et carrés de jours dont
/// des tâches sont (aussi) sous une racine sans date.
pub fn UNDATED_ROOT() -> Color {
    current().undated_root
}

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
/// Paramètres.
pub const ICON_SETTINGS: &str = "\u{f013}"; // fa-cog
/// Confirmation.
pub const ICON_CONFIRM: &str = "\u{f071}"; // fa-exclamation-triangle

// --- Fêtes légales : icône Nerd Font + couleur d'accent ---
// Codepoints BMP vérifiés dans InputMono Nerd Font (recherche par nom de
// glyphe) : fa-champagne_glasses, fa-egg, fa-briefcase, fa-medal, fa-church,
// fa-fire, fa-flag, fa-star, fa-hands_praying, fa-dove, fa-tree, fa-cross,
// fa-leaf, fa-spa, fa-sun_o, fa-gift, fa-landmark, fa-heart, fa-hand_fist,
// fa-flag_usa, fa-hammer, fa-ship, fa-shield, fa-drumstick_bite, et pour le
// Japon : fa-user_graduate, fa-torii_gate, fa-crown, fa-seedling, fa-child,
// fa-fish, fa-mountain, fa-hand_holding_heart, fa-person_running,
// fae-palette_color, fa-handshake_angle.
// Les dates viennent de grit_rs_core::holidays ; ici, présentation seule.
// Un seul pays est affiché à la fois (réglage) : les réutilisations
// d'icônes entre pays ne créent pas de collision visuelle.

/// Icône Nerd Font d'une fête légale (cellule calendrier, haut à gauche).
pub fn holiday_icon(h: grit_rs_core::holidays::Holiday) -> &'static str {
    use grit_rs_core::holidays::Holiday;
    match h {
        Holiday::NewYear => "\u{ef49}",         // fa-champagne_glasses
        Holiday::EasterMonday => "\u{ef80}",    // fa-egg
        Holiday::LabourDay => "\u{f0b1}",       // fa-briefcase
        Holiday::Victory1945 => "\u{ee6b}",     // fa-medal
        Holiday::Ascension => "\u{ede7}",       // fa-church
        Holiday::PentecostMonday => "\u{f06d}", // fa-fire (langues de feu)
        Holiday::NationalDay => "\u{f024}",     // fa-flag
        Holiday::Assumption => "\u{f005}",      // fa-star (étoile mariale)
        Holiday::AllSaints => "\u{eedb}",       // fa-hands_praying
        Holiday::Armistice => "\u{ed99}",       // fa-dove (paix)
        Holiday::Christmas => "\u{f1bb}",       // fa-tree (sapin)
        // --- Royaume-Uni ---
        Holiday::GoodFriday => "\u{eec3}",   // fa-cross
        Holiday::UkEarlyMay => "\u{f06c}",   // fa-leaf
        Holiday::UkSpringBank => "\u{ee82}", // fa-spa (floraison)
        Holiday::UkSummerBank => "\u{f185}", // fa-sun_o
        Holiday::BoxingDay => "\u{f06b}",    // fa-gift
        // --- États-Unis ---
        Holiday::UsMlk => "\u{ed99}",          // fa-dove (paix)
        Holiday::UsPresidents => "\u{eed0}",   // fa-landmark
        Holiday::UsMemorial => "\u{f004}",     // fa-heart (souvenir)
        Holiday::UsJuneteenth => "\u{eefd}",   // fa-hand_fist (liberté)
        Holiday::UsIndependence => "\u{ef20}", // fa-flag_usa
        Holiday::UsLabor => "\u{eeff}",        // fa-hammer
        Holiday::UsColumbus => "\u{f21a}",     // fa-ship
        Holiday::UsVeterans => "\u{f132}",     // fa-shield
        Holiday::UsThanksgiving => "\u{eef9}", // fa-drumstick_bite (dinde)
        // --- Japon ---
        Holiday::JpComingOfAge => "\u{edcb}", // fa-user_graduate (cérémonie)
        Holiday::JpNationalFoundation => "\u{eee6}", // fa-torii_gate
        Holiday::JpEmperorsBirthday => "\u{eeeb}", // fa-crown
        Holiday::JpVernalEquinox => "\u{ee82}", // fa-spa (floraison, sakura)
        Holiday::JpShowa => "\u{f1bb}",       // fa-tree
        Holiday::JpConstitution => "\u{eed0}", // fa-landmark
        Holiday::JpGreenery => "\u{eda7}",    // fa-seedling
        Holiday::JpChildrens => "\u{f1ae}",   // fa-child
        Holiday::JpMarine => "\u{ee41}",      // fa-fish
        Holiday::JpMountain => "\u{ef08}",    // fa-mountain
        Holiday::JpRespectForAged => "\u{ed9b}", // fa-hand_holding_heart
        Holiday::JpAutumnalEquinox => "\u{f06c}", // fa-leaf (momiji)
        Holiday::JpSports => "\u{ef0c}",      // fa-person_running
        Holiday::JpCulture => "\u{e22b}",     // fae-palette_color
        Holiday::JpLaborThanksgiving => "\u{ed9f}", // fa-handshake_angle
    }
}

/// Couleur daccent d'une fête légale (icône, ou numéro en repli étroit).
/// MAUVE est réservé à Toussaint (violet du recueillement) : la pilule
/// « aujourd'hui » est un fond, pas un avant-plan, pas de conflit visuel.
pub fn holiday_color(h: grit_rs_core::holidays::Holiday) -> Color {
    use grit_rs_core::holidays::Holiday;
    match h {
        Holiday::NewYear => YELLOW(),
        Holiday::EasterMonday => GREEN(),
        Holiday::LabourDay => RED(),
        Holiday::Victory1945 => BLUE(),
        Holiday::Ascension => CYAN(),
        Holiday::PentecostMonday => YELLOW(),
        Holiday::NationalDay => RED(),
        Holiday::Assumption => BLUE(),
        Holiday::AllSaints => MAUVE(),
        Holiday::Armistice => CYAN(),
        Holiday::Christmas => GREEN(),
        Holiday::GoodFriday => MAUVE(),
        Holiday::UkEarlyMay => GREEN(),
        Holiday::UkSpringBank => CYAN(),
        Holiday::UkSummerBank => YELLOW(),
        Holiday::BoxingDay => RED(),
        Holiday::UsMlk => CYAN(),
        Holiday::UsPresidents => BLUE(),
        Holiday::UsMemorial => RED(),
        Holiday::UsJuneteenth => MAUVE(),
        Holiday::UsIndependence => RED(),
        Holiday::UsLabor => YELLOW(),
        Holiday::UsColumbus => CYAN(),
        Holiday::UsVeterans => GREEN(),
        Holiday::UsThanksgiving => YELLOW(),
        Holiday::JpComingOfAge => CYAN(),
        Holiday::JpNationalFoundation => RED(),
        Holiday::JpEmperorsBirthday => YELLOW(),
        Holiday::JpVernalEquinox => GREEN(),
        Holiday::JpShowa => BLUE(),
        Holiday::JpConstitution => CYAN(),
        Holiday::JpGreenery => GREEN(),
        Holiday::JpChildrens => YELLOW(),
        Holiday::JpMarine => BLUE(),
        Holiday::JpMountain => GREEN(),
        Holiday::JpRespectForAged => CYAN(),
        Holiday::JpAutumnalEquinox => RED(), // momiji rouge
        Holiday::JpSports => YELLOW(),
        Holiday::JpCulture => BLUE(),
        Holiday::JpLaborThanksgiving => GREEN(),
    }
}

/// Style atténué (gris) pour hints, guides, ids, jours hors mois.
pub fn dim() -> Style {
    Style::default().fg(OVERLAY())
}

/// Style d'une checkbox / d'un statut.
pub fn status_style(s: Status) -> Style {
    match s {
        Status::Completed => Style::default().fg(GREEN()),
        Status::InProgress => Style::default().fg(YELLOW()),
        Status::Inactive => Style::default().fg(INACTIVE()),
        // `Status` is `#[non_exhaustive]` in mirt-core 0.6
        _ => Style::default().fg(INACTIVE()),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_mocha() {
        assert_eq!(DEFAULT_THEME, "mocha");
        assert!(lookup("mocha").is_some());
        assert!(lookup("nope").is_none());
        assert_eq!(resolve(None, None), "mocha");
    }

    #[test]
    fn resolve_prefers_env_then_meta() {
        assert_eq!(resolve(Some("nord"), Some("dracula")), "nord");
        assert_eq!(resolve(None, Some("dracula")), "dracula");
        // valeurs inconnues ignorées
        assert_eq!(resolve(Some("bogus"), Some("nord")), "nord");
        assert_eq!(resolve(Some("bogus"), Some("bogus")), "mocha");
        assert_eq!(resolve(Some("  "), None), "mocha");
    }

    #[test]
    fn registry_has_six_themes_and_cycle_names() {
        let names: Vec<&str> = theme_names().collect();
        assert_eq!(names.len(), 6);
        assert_eq!(names[0], "mocha");
        assert!(names.contains(&"rose-pine-dawn"));
    }

    #[test]
    fn set_current_switches_palette() {
        let before = BLUE();
        assert!(set_current("nord"));
        assert_eq!(current_name(), "nord");
        assert_ne!(BLUE(), before);
        assert!(!set_current("bogus"));
        assert_eq!(current_name(), "nord");
        // remise à zéro pour les autres tests du thread
        set_current(DEFAULT_THEME);
        assert_eq!(BLUE(), before);
    }
}
