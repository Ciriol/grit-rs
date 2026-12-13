//! Panneau agenda (tâches du jour / de la sélection).

use super::*;

pub(crate) fn draw_agenda_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let items = tui.agenda_items();
    let date_count = items
        .iter()
        .filter(|it| matches!(it, AgendaItem::Date(_)))
        .count();
    let title = t!(
        "tui-agenda-title",
        "count" => date_count,
        "date" => tui.cal_cursor.format("%Y-%m-%d").to_string()
    );
    let block = pane_block(
        theme::ICON_AGENDA,
        theme::YELLOW(),
        title,
        tui.focus == Focus::Agenda,
    );
    let inner = block.inner(area);
    tui.agenda_cells.clear();
    let mut list_items: Vec<ListItem> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        tui.agenda_cells.push((
            Rect {
                x: inner.x,
                y: inner.y + i as u16,
                width: inner.width,
                height: 1,
            },
            i,
        ));
        match item {
            AgendaItem::Separator => {
                list_items.push(ListItem::new(Line::from(Span::styled(
                    t!("tui-undated-roots"),
                    theme::dim(),
                ))));
            }
            AgendaItem::Root(r) => {
                let st = if r.open > 0 {
                    Style::default().fg(theme::YELLOW())
                } else {
                    Style::default().fg(theme::GREEN())
                };
                let done = r.total - r.open;
                let filled = if r.total > 0 {
                    ((done * 5 + r.total - 1) / r.total).clamp(0, 5) as usize
                } else {
                    0
                };
                let bar = format!("{}{}", "▰".repeat(filled), "▱".repeat(5 - filled));
                list_items.push(ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{} ", r.name),
                        Style::default()
                            .fg(theme::UNDATED_ROOT())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!("({}) ", r.id), theme::dim()),
                    Span::styled(bar, st),
                    Span::styled(format!(" {}/{}", r.open, r.total), st),
                ])));
            }
            AgendaItem::Date(r) => {
                let st = if r.open > 0 {
                    Style::default().fg(theme::YELLOW())
                } else {
                    Style::default().fg(theme::GREEN())
                };
                // jour de la semaine (day-0 = lundi .. day-6 = dimanche)
                let wd = NaiveDate::parse_from_str(&r.date, "%Y-%m-%d")
                    .map(|d| d.weekday().num_days_from_monday())
                    .unwrap_or(0);
                let dow = grit_rs_core::i18n::t(&format!("day-{wd}"));
                // étiquette relative vs aujourd'hui
                let today_d = NaiveDate::parse_from_str(&today(), "%Y-%m-%d")
                    .expect("today() is a valid date");
                let rel = match NaiveDate::parse_from_str(&r.date, "%Y-%m-%d") {
                    Ok(d) if d == today_d => t!("tui-agenda-today"),
                    Ok(d) if d == today_d + Duration::days(1) => t!("tui-agenda-tomorrow"),
                    Ok(d) if d == today_d - Duration::days(1) => t!("tui-agenda-yesterday"),
                    _ => String::new(),
                };
                // barre de progression ▰▱ sur 5 cellules
                let done = r.total - r.open;
                let filled = if r.total > 0 {
                    ((done * 5 + r.total - 1) / r.total).clamp(0, 5) as usize
                } else {
                    0
                };
                let bar = format!("{}{}", "▰".repeat(filled), "▱".repeat(5 - filled));
                // les racines dates prennent la couleur dédiée (gras conservé)
                let date_st = Style::default()
                    .fg(theme::DATE_ROOT())
                    .add_modifier(Modifier::BOLD);
                list_items.push(ListItem::new(Line::from(vec![
                    Span::styled(format!("{dow} "), theme::dim()),
                    Span::styled(format!("{} ", r.date), date_st),
                    Span::styled(
                        if rel.is_empty() {
                            String::new()
                        } else {
                            format!("({rel}) ")
                        },
                        Style::default().fg(theme::MAUVE()),
                    ),
                    Span::styled(bar, st),
                    Span::styled(format!(" {}/{}", r.open, r.total), st),
                ])));
            }
        }
    }
    if items.is_empty() {
        let p = Paragraph::new(Line::from(Span::styled(
            t!("tui-agenda-empty"),
            theme::dim(),
        )))
        .block(block);
        frame.render_widget(p, area);
        return;
    }
    let list = List::new(list_items)
        .block(block)
        .highlight_symbol("> ")
        .highlight_style(
            Style::default()
                .bg(theme::SURFACE0())
                .add_modifier(Modifier::BOLD),
        );
    let sel = tui.agenda_sel.min(items.len() - 1);
    let mut state = ListState::default().with_selected(Some(sel));
    frame.render_stateful_widget(list, area, &mut state);
}
