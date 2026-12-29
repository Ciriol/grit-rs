//! Barre de footer (raccourcis).

use super::*;

/// Séparateur de segments dans les chaînes de hints localisées (double espace,
/// présent dans en.ftl et fr.ftl). Si une locale ne l'utilise pas, la chaîne
/// est traitée comme un segment unique (dégradation gracieuse).
const HINT_SEP: &str = "  ";

/// Largeur d'affichage d'un texte, mesurée via ratatui (aucune dépendance
/// unicode-width supplémentaire).
fn text_width(s: &str) -> usize {
    Line::from(s).width()
}

/// Adapte les hints du footer à la largeur disponible (issue #57) : les
/// segments « touche: action » sont conservés **entiers**, dans l'ordre de la
/// chaîne localisée (les plus prioritaires d'abord), tant qu'ils tiennent dans
/// `max_width` ; on termine par « … » si des segments ont été écartés. Jamais
/// de coupure en plein mot, contrairement au rendu Paragraph brut.
pub(crate) fn fit_hints(text: &str, max_width: u16) -> String {
    let max = max_width as usize;
    if max == 0 || text_width(text) <= max {
        return text.to_string();
    }
    let segs: Vec<&str> = text
        .split(HINT_SEP)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut out = String::new();
    let mut kept = 0usize;
    for seg in &segs {
        let cand = if out.is_empty() {
            seg.to_string()
        } else {
            format!("{out}{HINT_SEP}{seg}")
        };
        // réserve 2 colonnes pour « … » tant que d'autres segments suivent
        let reserve = if kept + 1 < segs.len() { 2 } else { 0 };
        if text_width(&cand) + reserve > max {
            break;
        }
        out = cand;
        kept += 1;
    }
    if kept < segs.len() {
        if out.is_empty() {
            // même le premier segment ne tient pas : signaler la truncation
            if text_width("…") <= max {
                out = "…".to_string();
            }
        } else if text_width(&out) + 2 <= max {
            out.push_str(" …");
        }
    }
    out
}

pub(crate) fn draw_footer(tui: &Tui, frame: &mut Frame, area: Rect) {
    let mut msg_line = Line::from("");
    if let Some(m) = &tui.message {
        msg_line = Line::from(Span::styled(
            m.text.clone(),
            if m.error {
                Style::default().fg(theme::RED())
            } else {
                Style::default().fg(theme::GREEN())
            },
        ));
    }
    let hints_text = match tui.focus {
        Focus::Calendar => t!("tui-hint-calendar"),
        Focus::Agenda => t!("tui-hint-agenda"),
        Focus::Tree => t!("tui-hint-tree"),
    };
    // issue #57 : filtrer les hints à la largeur du terminal (plus de coupure
    // en plein mot sur terminaux étroits)
    let hints_text = fit_hints(&hints_text, area.width);
    let hints = Line::from(Span::styled(hints_text, theme::dim()));
    frame.render_widget(Paragraph::new(vec![msg_line, hints]), area);
}
