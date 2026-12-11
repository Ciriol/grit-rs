//! Panneau statistiques.

use super::*;

pub(crate) fn draw_stat(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_STAT, theme::BLUE()),
            Span::raw(format!(" {}", t!("tui-stat-title"))),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
    let mut lines: Vec<Line> = Vec::new();
    if let Some(id) = tui.selected_id()
        && let Some(n) = tui.graph.get(id)
    {
        let _ = n;
        for l in text::stat_lines(&tui.graph, id) {
            lines.push(Line::from(Span::raw(l)));
        }
        let parents: Vec<String> = tui
            .graph
            .get(id)
            .map(|n| n.parents.iter().map(|p| format!("({p})")).collect())
            .unwrap_or_default();
        let children: Vec<String> = tui
            .graph
            .get(id)
            .map(|n| n.children.iter().map(|c| format!("({c})")).collect())
            .unwrap_or_default();
        if !parents.is_empty() {
            lines.push(Line::from(Span::styled(
                t!("tui-parents", "list" => parents.join(" ")),
                theme::dim(),
            )));
        }
        if !children.is_empty() {
            lines.push(Line::from(Span::styled(
                t!("tui-children", "list" => children.join(" ")),
                theme::dim(),
            )));
        }
    }
    frame.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true }),
        area,
    );
}
