//! Panneau arbre (tree) du dashboard.

use super::*;

pub(crate) fn draw_tree(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let height = area.height.saturating_sub(2) as usize; // borders
    // keep selection visible
    if tui.selected < tui.scroll {
        tui.scroll = tui.selected;
    }
    if height > 0 && tui.selected >= tui.scroll + height {
        tui.scroll = tui.selected + 1 - height;
    }
    if tui.scroll + height > tui.rows.len() && tui.rows.len() >= height {
        tui.scroll = tui.rows.len() - height;
    }

    let view_root = tui.graph.get(tui.view_id).cloned();
    let view_is_date = view_root
        .as_ref()
        .map(|n| n.is_date_node())
        .unwrap_or(false);
    let view_date = view_root
        .as_ref()
        .map(|n| n.name.clone())
        .unwrap_or_default();

    let mut lines: Vec<Line> = Vec::new();
    for (i, row) in tui.rows.iter().enumerate() {
        if row.id == -1 {
            // separator before the undated root nodes
            let mut line = Line::from(Span::styled(t!("tui-undated-roots"), theme::dim()));
            if i == tui.selected {
                line = line.style(Style::default().bg(theme::SURFACE0()));
            }
            lines.push(line);
            continue;
        }
        let Some(n) = tui.graph.get(row.id) else {
            continue;
        };
        let mut spans: Vec<Span> = Vec::new();
        if row.depth > 0 {
            for g in &row.guides[..row.depth - 1] {
                spans.push(Span::styled(if *g { "│   " } else { "    " }, theme::dim()));
            }
            let branch = if row.multi_parent {
                if row.is_last { "└·· " } else { "├·· " }
            } else if row.is_last {
                "└── "
            } else {
                "├── "
            };
            spans.push(Span::styled(branch, theme::dim()));
        }
        let st = tui.graph.status(n.id);
        let mut checkbox = st.checkbox().to_string();
        if view_is_date
            && st == Status::Completed
            && !n.is_completed_on_date(&view_date, DAY_START_OFFSET_HOURS)
        {
            checkbox = "[*]".to_string();
        }
        let cb_style = if checkbox == "[*]" {
            Style::default().fg(theme::BLUE())
        } else {
            theme::status_style(st)
        };
        spans.push(Span::styled(checkbox + " ", cb_style));
        let name_style = if n.is_root() {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        spans.push(Span::styled(n.name.clone(), name_style));
        if n.parents.len() > 1 {
            // issue #59 : badge discret « ⇄ N » (N = nombre de parents) pour
            // surface les relations DAG sans ouvrir le mod graphe ; basé sur
            // le nœud (pas sur row.multi_parent) pour couvrir aussi les
            // lignes de profondeur 0 où le guide pointillé n'apparaît pas
            spans.push(Span::styled(
                format!(" ⇄ {}", n.parents.len()),
                theme::dim(),
            ));
        }
        spans.push(Span::styled(
            format!(" {}", text::id_label(n)),
            theme::dim(),
        ));
        if row.has_children && tui.collapsed.contains(&row.id) {
            spans.push(Span::styled(" …", theme::dim()));
        }
        let mut line = Line::from(spans);
        if i == tui.selected {
            line = line.style(Style::default().bg(theme::SURFACE0()));
        }
        lines.push(line);
    }

    let title = if let Some(f) = &tui.filter {
        t!("tui-tree-title-filter", "f" => f)
    } else {
        t!("tui-tree-title")
    };
    let block = pane_block(
        theme::ICON_TREE,
        theme::GREEN(),
        title,
        tui.focus == Focus::Tree,
    );
    tui.tree_area = area;
    let visible: Vec<Line> = lines.into_iter().skip(tui.scroll).collect();
    frame.render_widget(Paragraph::new(visible).block(block), area);
}
