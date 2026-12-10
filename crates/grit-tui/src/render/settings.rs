//! Écran des paramètres.

use super::*;

/// selected row is highlighted; Enter/space/←/→ activates (cycles, toggles
/// or runs the action), Esc/q/S closes.
pub(crate) fn draw_settings(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let rect = super::overlays::centered_rect(72, 62, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_SETTINGS, theme::BLUE()),
            Span::raw(format!(" {}", t!("tui-settings-title"))),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let sel = match tui.mode {
        Mode::Settings { sel } => sel,
        _ => 0,
    };
    let rows = tui.settings_rows();
    let mut lines: Vec<Line> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let mut line = Line::from(vec![
            Span::styled(
                format!("{}: ", r.label),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::styled(r.value.clone(), Style::default().fg(theme::CYAN())),
        ]);
        if i == sel {
            line = line.style(Style::default().bg(theme::SURFACE0()));
        }
        lines.push(line);
    }
    lines.push(Line::default());
    lines.push(Line::from(Span::styled(
        t!("tui-settings-hint"),
        theme::dim(),
    )));
    frame.render_widget(Paragraph::new(lines), inner);
}
