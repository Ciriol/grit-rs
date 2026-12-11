//! Barre de footer (raccourcis).

use super::*;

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
    let hints = Line::from(Span::styled(hints_text, theme::dim()));
    frame.render_widget(Paragraph::new(vec![msg_line, hints]), area);
}
