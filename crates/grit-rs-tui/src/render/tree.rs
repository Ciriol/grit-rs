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
    let view_is_date = is_date_node(&tui.graph, tui.view_id);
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
            && !n
                .is_completed_on_date(&view_date, DAY_START_OFFSET_HOURS)
                .unwrap_or(false)
        {
            checkbox = "[*]".to_string();
        }
        let cb_style = if checkbox == "[*]" {
            Style::default().fg(theme::BLUE())
        } else {
            theme::status_style(st)
        };
        spans.push(Span::styled(checkbox + " ", cb_style));
        let name_style = if tui.graph.parents(n.id).is_empty() {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        spans.push(Span::styled(n.name.clone(), name_style));
        // issue #62 : badge ⇄ étendu pour les tâches d'intervalle (déclarée X
        // + échéance Y). Variante A (rôles explicites) si la largeur le
        // permet, sinon variante B (compacte), sinon repli sur le badge #59.
        // Dans l'arbre d'un jour date, la date de la vue est exclue : on ne
        // montre que l'autre date.
        let interval = row.date_roles.iter().any(|(_, r)| *r == LinkRole::Declared)
            && row.date_roles.iter().any(|(_, r)| *r == LinkRole::Due);
        let extra_roles = row.date_roles.iter().any(|(_, role)| {
            matches!(role, LinkRole::Occurrence | LinkRole::Start | LinkRole::End)
        });
        if interval || extra_roles {
            let roles: Vec<&(String, LinkRole)> = row
                .date_roles
                .iter()
                .filter(|(d, _)| !(view_is_date && d.as_str() == view_date.as_str()))
                .collect();
            let declared = roles
                .iter()
                .find(|(_, r)| *r == LinkRole::Declared)
                .map(|(d, _)| d.as_str());
            let due = roles
                .iter()
                .find(|(_, r)| *r == LinkRole::Due)
                .map(|(d, _)| d.as_str());
            // largeur dispo : panneau − bordures − spans déjà posés − suffixe
            // (id + marqueur de repli).
            let base_w: usize = spans.iter().map(|s| s.width()).sum();
            let id_w = Line::from(Span::raw(format!(" {}", text::id_label(n)))).width();
            let collapse_w = if row.has_children && tui.collapsed.contains(&row.id) {
                2
            } else {
                0
            };
            let avail = (area.width as usize).saturating_sub(2 + base_w + id_w + collapse_w);
            let fits = |s: &str| Line::from(Span::raw(s.to_string())).width() <= avail;
            let mut badge: Option<String> = None;
            if !interval && !roles.is_empty() {
                let detailed = roles
                    .iter()
                    .map(|(date, role)| {
                        format!(
                            "{} {}",
                            grit_rs_core::i18n::t(role.label_key()),
                            short_date(date)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                let compact = roles
                    .iter()
                    .map(|(date, _)| short_date(date))
                    .collect::<Vec<_>>()
                    .join("→");
                let a = format!(" ⇄ {detailed}");
                let b = format!(" ⇄ {compact}");
                if fits(&a) {
                    badge = Some(a);
                } else if fits(&b) {
                    badge = Some(b);
                }
            } else if let (Some(x), Some(y)) = (declared, due) {
                let a = format!(
                    " ⇄ {} {} · {} {}",
                    t!("role-declared"),
                    short_date(x),
                    t!("role-due"),
                    short_date(y)
                );
                let b = format!(" ⇄ {}→{}", short_date(x), short_date(y));
                if fits(&a) {
                    badge = Some(a);
                } else if fits(&b) {
                    badge = Some(b);
                }
            } else if let Some((d, r)) = roles.first() {
                let a = format!(
                    " ⇄ {} {}",
                    grit_rs_core::i18n::t(r.label_key()),
                    short_date(d.as_str())
                );
                let b = format!(" ⇄ {}", short_date(d.as_str()));
                if fits(&a) {
                    badge = Some(a);
                } else if fits(&b) {
                    badge = Some(b);
                }
            }
            if let Some(b) = badge {
                spans.push(Span::styled(b, theme::dim()));
            } else if tui.graph.parents(n.id).len() > 1 {
                spans.push(Span::styled(
                    format!(" ⇄ {}", tui.graph.parents(n.id).len()),
                    theme::dim(),
                ));
            }
        } else if tui.graph.parents(n.id).len() > 1 {
            // issue #59 : badge discret « ⇄ N » (N = nombre de parents) pour
            // surface les relations DAG sans ouvrir le mod graphe ; basé sur
            // le nœud (pas sur row.multi_parent) pour couvrir aussi les
            // lignes de profondeur 0 où le guide pointillé n'apparaît pas
            spans.push(Span::styled(
                format!(" ⇄ {}", tui.graph.parents(n.id).len()),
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
