//! Overlays modaux : saisie, confirmation, dates, palette de commandes.

use super::*;

pub(crate) fn centered_rect(px: u16, py: u16, r: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - py) / 2),
        Constraint::Percentage(py),
        Constraint::Percentage((100 - py) / 2),
    ])
    .split(r);
    Layout::horizontal([
        Constraint::Percentage((100 - px) / 2),
        Constraint::Percentage(px),
        Constraint::Percentage((100 - px) / 2),
    ])
    .split(popup_layout[1])[1]
}

pub(crate) fn draw_input(tui: &Tui, frame: &mut Frame, prompt: String, buf: &str, cursor: usize) {
    let _ = tui;
    let area = centered_rect(60, 18, frame.area());
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(format!(" {prompt} "))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let p = Paragraph::new(Line::from(Span::raw(buf.to_string()))).block(block);
    frame.render_widget(p, area);
    let x = area.x + 1 + cursor as u16;
    let y = area.y + 1;
    frame.set_cursor_position((x.min(area.x + area.width - 2), y));
}

pub(crate) fn draw_confirm(frame: &mut Frame, prompt: &str) {
    let area = centered_rect(50, 15, frame.area());
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(format!(
            "{} {}",
            theme::ICON_CONFIRM,
            t!("tui-confirm-title")
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let p = Paragraph::new(Line::from(vec![
        Span::raw(format!("{prompt}\n\n")),
        Span::styled(t!("tui-confirm-yn"), Style::default().fg(theme::YELLOW())),
    ]))
    .block(block);
    frame.render_widget(p, area);
}

pub(crate) fn draw_dates(frame: &mut Frame, area: Rect, items: &[String], selected: usize) {
    let rect = centered_rect(40, 60, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_CALENDAR, theme::CYAN()),
            Span::raw(format!(" {}", t!("tui-dates-title"))),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let list_items: Vec<ListItem> = items.iter().map(|i| ListItem::new(i.clone())).collect();
    let list = List::new(list_items).block(block).highlight_style(
        Style::default()
            .bg(theme::SURFACE0())
            .add_modifier(Modifier::BOLD),
    );
    let mut state =
        ListState::default().with_selected(Some(selected.min(items.len().saturating_sub(1))));
    frame.render_stateful_widget(list, rect, &mut state);
}

pub(crate) fn draw_palette(frame: &mut Frame, area: Rect, query: &str, selected: usize) {
    let rect = centered_rect(60, 60, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(format!(
            "{} {}",
            theme::ICON_PALETTE,
            t!("tui-palette-title")
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let filtered: Vec<PalCmd> = PalCmd::all()
        .iter()
        .copied()
        .filter(|c| c.label().to_lowercase().contains(&query.to_lowercase()))
        .collect();
    let items: Vec<ListItem> = filtered.iter().map(|c| ListItem::new(c.label())).collect();
    let chunks = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).split(rect);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(":{query}"),
            Style::default().fg(theme::CYAN()),
        ))),
        chunks[0],
    );
    let list = List::new(items).block(block).highlight_style(
        Style::default()
            .bg(theme::SURFACE0())
            .add_modifier(Modifier::BOLD),
    );
    let mut state =
        ListState::default().with_selected(Some(selected.min(filtered.len().saturating_sub(1))));
    frame.render_stateful_widget(list, chunks[1], &mut state);
}
