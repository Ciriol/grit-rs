//! Vue dashboard par défaut : disposition des panneaux.

use super::*;
use super::{agenda, calendar, stat, tree};

/// Largeur sous laquelle le dashboard replie le calendrier mensuel en bande
/// « 1 semaine » (issue #60 variante N1).
const NARROW_WIDTH: u16 = 90;

/// Default view: tree top-left and agenda (or stat panel) bottom-left,
/// calendar pane on the whole right side. Under NARROW_WIDTH (issue #60
/// variante N1, validée utilisateur) : tree full height on the left, right
/// column = week strip on top of the agenda (the month is folded away).
pub(crate) fn draw_dashboard(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    if area.width < NARROW_WIDTH {
        let cols = Layout::horizontal([Constraint::Percentage(62), Constraint::Percentage(38)])
            .split(area);
        tree::draw_tree(tui, frame, cols[0]);
        let right = Layout::vertical([Constraint::Length(5), Constraint::Min(3)]).split(cols[1]);
        calendar::draw_week_strip(tui, frame, right[0]);
        if tui.show_stat {
            stat::draw_stat(tui, frame, right[1]);
        } else {
            agenda::draw_agenda_pane(tui, frame, right[1]);
        }
        return;
    }
    let cols =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(area);
    let rows =
        Layout::vertical([Constraint::Percentage(60), Constraint::Percentage(40)]).split(cols[0]);
    tree::draw_tree(tui, frame, rows[0]);
    if tui.show_stat {
        stat::draw_stat(tui, frame, rows[1]);
    } else {
        agenda::draw_agenda_pane(tui, frame, rows[1]);
    }
    calendar::draw_calendar_pane(tui, frame, cols[1]);
}
