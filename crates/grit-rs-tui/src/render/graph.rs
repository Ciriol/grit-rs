//! Vue graphe (DAG) plein écran.

use super::*;

pub(crate) fn cell_style(
    tui: &Tui,
    c: &grit_rs_core::graphviz::Cell,
    sel: Option<grit_rs_core::model::NodeId>,
) -> Style {
    use grit_rs_core::model::Status;
    let mut st = if c.border || c.text != ' ' {
        let fg = match c.node.map(|id| tui.graph.status(id)) {
            Some(Status::Completed) => theme::GREEN(),
            Some(Status::InProgress) => theme::YELLOW(),
            _ => theme::INACTIVE(),
        };
        Style::default().fg(fg)
    } else {
        theme::dim()
    };
    if c.text != ' '
        && c.node
            .and_then(|id| tui.graph.get(id))
            .map(|n| n.is_root())
            .unwrap_or(false)
    {
        st = st.add_modifier(Modifier::BOLD);
    }
    if c.node.is_some() && c.node == sel {
        st = st.bg(theme::SURFACE0());
    }
    st
}

pub(crate) fn draw_graph(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let Some(layout) = &tui.graph_layout else {
        return;
    };
    let (sel, sx, sy) = match tui.mode {
        Mode::Graph {
            sel,
            scroll_x,
            scroll_y,
        } => (sel, scroll_x, scroll_y),
        _ => (0, 0, 0),
    };
    let title = match (tui.graph_show_all, tui.graph_ids_only) {
        (true, true) => t!("tui-graph-title-all-ids"),
        (true, false) => t!("tui-graph-title-all"),
        (false, true) => t!("tui-graph-title-ids", "root" => tui.graph_root),
        (false, false) => t!("tui-graph-title", "root" => tui.graph_root),
    };
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_GRAPH, theme::MAUVE()),
            Span::raw(format!(" {}", title)),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::BLUE()));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    tui.graph_area = inner;

    let sel_id = layout.boxes.get(sel).map(|b| b.id);
    let mut lines: Vec<Line> = Vec::new();
    for y in 0..inner.height {
        let gy = y as usize + sy as usize;
        let mut spans: Vec<Span> = Vec::new();
        let mut cur_style = Style::default();
        let mut cur_text = String::new();
        if gy < layout.h {
            for x in 0..inner.width {
                let gx = x as usize + sx as usize;
                if gx >= layout.w {
                    break;
                }
                let c = layout.at(gx, gy);
                let style = cell_style(tui, c, sel_id);
                if style != cur_style && !cur_text.is_empty() {
                    spans.push(Span::styled(std::mem::take(&mut cur_text), cur_style));
                }
                cur_style = style;
                let ch = if c.text != ' ' {
                    c.text
                } else if c.arrow {
                    '▶'
                } else {
                    grit_rs_core::graphviz::mask_char(c.mask)
                };
                cur_text.push(ch);
            }
        }
        if !cur_text.is_empty() {
            spans.push(Span::styled(cur_text, cur_style));
        }
        lines.push(Line::from(spans));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}
