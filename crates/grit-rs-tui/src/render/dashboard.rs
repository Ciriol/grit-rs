//! Vue dashboard par défaut : disposition des panneaux.

use super::*;
use super::{agenda, calendar, stat, tree};

/// Default view: tree top-left and agenda (or stat panel) bottom-left,
/// calendar pane on the whole right side.
pub(crate) fn draw_dashboard(tui: &mut Tui, frame: &mut Frame, area: Rect) {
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
