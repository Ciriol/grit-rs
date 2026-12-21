//! Écran d’aide.

use super::*;

pub(crate) fn draw_help(frame: &mut Frame, area: Rect) {
    let rect = super::overlays::centered_rect(92, 92, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_HELP, theme::MAUVE()),
            Span::raw(format!(" {}", t!("tui-help-title"))),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    // (section title key, [(keys, description key), ...])
    let sections: [(&str, &[(&str, &str)]); 7] = [
        (
            "tui-help-sec-nav",
            &[
                ("j/k, ↑/↓", "tui-help-nav-move"),
                ("Home / G", "tui-help-nav-top"),
                ("Ctrl-d/Ctrl-u", "tui-help-nav-page"),
                ("Tab", "tui-help-nav-mod"),
                ("BackTab / c", "tui-help-nav-pane"),
            ],
        ),
        (
            "tui-help-sec-tasks",
            &[
                ("space / x", "tui-help-task-check"),
                ("C", "tui-help-task-hide"),
                ("O", "tui-help-task-sort"),
                ("/", "tui-help-task-filter"),
            ],
        ),
        (
            "tui-help-sec-edit",
            &[
                ("a / A", "tui-help-edit-add"),
                ("r", "tui-help-edit-rename"),
                ("e", "tui-help-edit-alias"),
                ("d / D", "tui-help-edit-del"),
                ("i", "tui-help-edit-import"),
                ("←/→, Home/End, Del", "tui-help-edit-cursor"),
            ],
        ),
        (
            "tui-help-sec-links",
            &[
                ("L", "tui-help-link-l"),
                ("u", "tui-help-link-u"),
                ("m", "tui-help-link-m"),
            ],
        ),
        (
            "tui-help-sec-views",
            &[
                ("h/←, l/→/Enter", "tui-help-view-fold"),
                ("g / w", "tui-help-view-graph"),
                ("w puis c/f/L/u/m", "tui-help-graph-keys"),
                ("t / T / ,/.", "tui-help-view-dates"),
                ("v", "tui-help-view-node"),
                ("s", "tui-help-view-stat"),
                ("mouse click", "tui-help-view-click"),
            ],
        ),
        (
            "tui-help-sec-cal",
            &[
                ("←/→/h/l ↑/↓/j/k", "tui-help-cal-move"),
                ("[ / ]", "tui-help-cal-month"),
                ("t", "tui-help-cal-today"),
                ("W", "tui-help-cal-week"),
                ("Enter", "tui-help-cal-enter"),
                ("a", "tui-help-cal-add"),
                ("agenda j/k+Enter", "tui-help-cal-agenda"),
            ],
        ),
        (
            "tui-help-sec-misc",
            &[
                (":", "tui-help-misc-palette"),
                ("p", "tui-help-misc-theme"),
                ("S", "tui-help-misc-settings"),
                ("R", "tui-help-misc-reload"),
                ("?", "tui-help-misc-help"),
                ("Esc", "tui-help-misc-cancel"),
                ("q", "tui-help-misc-quit"),
            ],
        ),
    ];
    let key_w = 20usize;
    let build = |range: std::ops::Range<usize>| -> Vec<Line> {
        let mut lines: Vec<Line> = Vec::new();
        for (title_key, rows) in &sections[range] {
            lines.push(Line::from(Span::styled(
                format!(" {}", grit_rs_core::i18n::t(title_key)),
                Style::default()
                    .fg(theme::MAUVE())
                    .add_modifier(Modifier::BOLD),
            )));
            for (keys, desc_key) in *rows {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("  {:<key_w$}", keys),
                        Style::default()
                            .fg(theme::BLUE())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(grit_rs_core::i18n::t(desc_key)),
                ]));
            }
            lines.push(Line::from(""));
        }
        lines
    };
    let mid = sections.len() / 2 + 1;
    let rows = Layout::vertical([Constraint::Min(1), Constraint::Length(3)]).split(inner);
    let cols =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[0]);
    frame.render_widget(
        Paragraph::new(build(0..mid)).wrap(Wrap { trim: true }),
        cols[0],
    );
    frame.render_widget(
        Paragraph::new(build(mid..sections.len())).wrap(Wrap { trim: true }),
        cols[1],
    );
    let notes = vec![
        Line::from(Span::styled(t!("tui-help-note-multi"), theme::dim())),
        Line::from(Span::styled(t!("tui-help-note-star"), theme::dim())),
        Line::from(Span::styled(t!("tui-help-note-armed"), theme::dim())),
    ];
    frame.render_widget(Paragraph::new(notes).wrap(Wrap { trim: true }), rows[1]);
}
