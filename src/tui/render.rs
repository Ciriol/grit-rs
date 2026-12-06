//! ratatui rendering for the TUI.

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::model::{today, Status, DAY_START_OFFSET_HOURS};
use crate::store::DateStat;
use crate::text;
use crate::tui::state::{Focus, Mode, PalCmd, Tui};

fn dim() -> Style {
    Style::default().fg(Color::DarkGray)
}

fn status_style(s: Status) -> Style {
    match s {
        Status::Completed => Style::default().fg(Color::Green),
        Status::InProgress => Style::default().fg(Color::Yellow),
        Status::Inactive => Style::default().fg(Color::Gray),
    }
}

pub fn draw(tui: &mut Tui, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(2),
    ])
    .split(area);

    draw_header(tui, frame, chunks[0]);

    let main = chunks[1];
    if matches!(tui.mode, Mode::Graph { .. }) {
        draw_graph(tui, frame, main);
    } else {
        draw_dashboard(tui, frame, main);
    }

    draw_footer(tui, frame, chunks[2]);

    match &tui.mode {
        Mode::Input(st) => draw_input(tui, frame, st.prompt.clone(), &st.buf),
        Mode::Confirm(st) => draw_confirm(frame, &st.prompt),
        Mode::Help => draw_help(frame, area),
        Mode::Dates { items, selected } => draw_dates(frame, area, items, *selected),
        Mode::Palette { query, selected } => draw_palette(frame, area, query, *selected),
        Mode::Normal | Mode::Graph { .. } => {}
    }
}

fn draw_header(tui: &Tui, frame: &mut Frame, area: Rect) {
    let h = Layout::horizontal([Constraint::Min(10), Constraint::Length(46)]).split(area);
    let view_node = tui.graph.get(tui.view_id);
    let mut left = vec![Span::styled(
        " grit-rs ",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )];
    if let Some(n) = view_node {
        let st = tui.graph.status(n.id);
        left.push(Span::styled(
            format!("{} ", st.checkbox()),
            status_style(st),
        ));
        left.push(Span::styled(
            n.name.clone(),
            Style::default().add_modifier(Modifier::BOLD),
        ));
        left.push(Span::styled(format!(" {}", text::id_label(n)), dim()));
    } else {
        left.push(Span::styled(format!(" {}", tui.view), Style::default()));
    }
    frame.render_widget(Paragraph::new(Line::from(left)), h[0]);

    let mut right_spans = Vec::new();
    if let Some(f) = &tui.filter {
        right_spans.push(Span::styled(
            format!("filter: {f} "),
            Style::default().fg(Color::Magenta),
        ));
    }
    if let Some(a) = &tui.armed {
        right_spans.push(Span::styled(
            format!("{a:?}"),
            Style::default().fg(Color::Magenta),
        ));
    }
    right_spans.push(Span::styled(
        format!(" panneau:{} ", tui.focus.name()),
        Style::default().fg(Color::Cyan),
    ));
    right_spans.push(Span::styled(
        format!(
            " tri:{:?}{} ",
            tui.sort_mode,
            if tui.hide_completed { " -cochés" } else { "" }
        ),
        dim(),
    ));
    right_spans.push(Span::styled(" ?: aide  q: quitter", dim()));
    frame.render_widget(
        Paragraph::new(Line::from(right_spans)).alignment(Alignment::Right),
        h[1],
    );
}

fn draw_tree(tui: &mut Tui, frame: &mut Frame, area: Rect) {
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
            let mut line = Line::from(Span::styled("── racines sans date ──", dim()));
            if i == tui.selected {
                line = line.style(Style::default().bg(Color::DarkGray));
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
                spans.push(Span::styled(if *g { "│   " } else { "    " }, dim()));
            }
            let branch = if row.multi_parent {
                if row.is_last {
                    "└·· "
                } else {
                    "├·· "
                }
            } else if row.is_last {
                "└── "
            } else {
                "├── "
            };
            spans.push(Span::styled(branch, dim()));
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
            Style::default().fg(Color::Blue)
        } else {
            status_style(st)
        };
        spans.push(Span::styled(checkbox + " ", cb_style));
        let name_style = if n.is_root() {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        spans.push(Span::styled(n.name.clone(), name_style));
        spans.push(Span::styled(format!(" {}", text::id_label(n)), dim()));
        if row.has_children && tui.collapsed.contains(&row.id) {
            spans.push(Span::styled(" …", dim()));
        }
        let mut line = Line::from(spans);
        if i == tui.selected {
            line = line.style(Style::default().bg(Color::DarkGray));
        }
        lines.push(line);
    }

    let title = if tui.filter.is_some() {
        format!(" arbre (filtre: {}) ", tui.filter.as_deref().unwrap_or(""))
    } else {
        " arbre ".to_string()
    };
    let block = pane_block(title, tui.focus == Focus::Tree);
    tui.tree_area = area;
    let visible: Vec<Line> = lines.into_iter().skip(tui.scroll).collect();
    frame.render_widget(Paragraph::new(visible).block(block), area);
}

fn cell_style(tui: &Tui, c: &crate::graphviz::Cell, sel: Option<crate::model::NodeId>) -> Style {
    use crate::model::Status;
    let mut st = if c.border || c.text != ' ' {
        let fg = match c.node.map(|id| tui.graph.status(id)) {
            Some(Status::Completed) => Color::Green,
            Some(Status::InProgress) => Color::Yellow,
            _ => Color::Gray,
        };
        Style::default().fg(fg)
    } else {
        Style::default().fg(Color::DarkGray)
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
        st = st.bg(Color::DarkGray);
    }
    st
}

fn draw_graph(tui: &mut Tui, frame: &mut Frame, area: Rect) {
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
    let block = Block::default()
        .title(format!(
            " graphe de ({}) — j/k: nœud  ←/→/PgUp/PgDn: pan  espace: check  Entrée: arbre  w/Échap: retour ",
            tui.graph_root
        ))
        .borders(Borders::ALL);
    let inner = block.inner(area);
    frame.render_widget(block, area);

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
                    crate::graphviz::mask_char(c.mask)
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

fn draw_stat(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let block = Block::default().title(" stat ").borders(Borders::ALL);
    let mut lines: Vec<Line> = Vec::new();
    if let Some(id) = tui.selected_id() {
        if let Some(n) = tui.graph.get(id) {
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
                    format!("parents: {}", parents.join(" ")),
                    dim(),
                )));
            }
            if !children.is_empty() {
                lines.push(Line::from(Span::styled(
                    format!("children: {}", children.join(" ")),
                    dim(),
                )));
            }
        }
    }
    frame.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true }),
        area,
    );
}

const MONTHS_FR: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

fn pane_block(title: String, focused: bool) -> Block<'static> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(if focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        })
}

/// Default view: tree top-left and agenda (or stat panel) bottom-left,
/// calendar pane on the whole right side.
fn draw_dashboard(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let cols =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(area);
    let rows =
        Layout::vertical([Constraint::Percentage(60), Constraint::Percentage(40)]).split(cols[0]);
    draw_tree(tui, frame, rows[0]);
    if tui.show_stat {
        draw_stat(tui, frame, rows[1]);
    } else {
        draw_agenda_pane(tui, frame, rows[1]);
    }
    draw_calendar_pane(tui, frame, cols[1]);
}

fn draw_calendar_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let cursor = tui.cal_cursor;
    let week_monday = tui.week_monday;
    let stats = tui.cal_month_stats();
    let mut by_date: HashMap<String, &DateStat> = HashMap::new();
    for s in &stats {
        by_date.insert(s.date.clone(), s);
    }
    let anchor = Tui::month_anchor(cursor, week_monday);
    let today_d = NaiveDate::parse_from_str(&today(), "%Y-%m-%d").unwrap();
    let title = format!(
        " calendrier — {} {} ",
        MONTHS_FR[cursor.month0() as usize],
        cursor.year()
    );
    let block = pane_block(title, tui.focus == Focus::Calendar);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    tui.cal_cells.clear();
    if inner.width < 7 || inner.height < 2 {
        return;
    }
    let mut days_fr = ["lu", "ma", "me", "je", "ve", "sa", "di"];
    if !week_monday {
        days_fr.rotate_right(1);
    }
    let head = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    };
    let hcols = Layout::horizontal([Constraint::Ratio(1, 7); 7]).split(head);
    for (i, d) in days_fr.iter().enumerate() {
        frame.render_widget(
            Paragraph::new(*d).alignment(Alignment::Center).style(dim()),
            hcols[i],
        );
    }
    let grid = Rect {
        x: inner.x,
        y: inner.y + 1,
        width: inner.width,
        height: inner.height.saturating_sub(1),
    };
    let rows = Layout::vertical([Constraint::Ratio(1, 6); 6]).split(grid);
    for week in 0..6usize {
        let cols = Layout::horizontal([Constraint::Ratio(1, 7); 7]).split(rows[week]);
        for dow in 0..7usize {
            let d = anchor + Duration::days((week * 7 + dow) as i64);
            let cell = cols[dow];
            tui.cal_cells.push((cell, d));
            let in_month = d.month() == cursor.month() && d.year() == cursor.year();
            let mut st = Style::default();
            if !in_month {
                st = st.fg(Color::DarkGray);
            }
            if d == today_d {
                st = st.fg(Color::Cyan).add_modifier(Modifier::BOLD);
            }
            if d == cursor {
                st = st.bg(Color::DarkGray).add_modifier(Modifier::BOLD);
            }
            let key = d.format("%Y-%m-%d").to_string();
            let (second, second_st) = match by_date.get(&key) {
                Some(s) if s.total > 0 => (
                    format!("{}/{}", s.open, s.total),
                    if s.open > 0 {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::Green)
                    },
                ),
                _ => (String::new(), Style::default()),
            };
            let p = Paragraph::new(vec![
                Line::from(Span::styled(format!("{:2}", d.day()), st)),
                Line::from(Span::styled(
                    second,
                    if in_month { second_st } else { dim() },
                )),
            ]);
            frame.render_widget(p, cell);
        }
    }
}

fn draw_agenda_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let rows = tui.cal_agenda_rows();
    let title = format!(
        " agenda — {} jours à partir du {} ",
        rows.len(),
        tui.cal_cursor.format("%Y-%m-%d")
    );
    let block = pane_block(title, tui.focus == Focus::Agenda);
    let inner = block.inner(area);
    tui.agenda_cells.clear();
    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            tui.agenda_cells.push((
                Rect {
                    x: inner.x,
                    y: inner.y + i as u16,
                    width: inner.width,
                    height: 1,
                },
                i,
            ));
            let st = if r.open > 0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Green)
            };
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{}  ", r.date),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{}/{}", r.open, r.total), st),
                Span::styled(" ouverts", dim()),
            ]))
        })
        .collect();
    if rows.is_empty() {
        let p = Paragraph::new(Line::from(Span::styled(
            " aucune tâche dans les 30 prochains jours ",
            dim(),
        )))
        .block(block);
        frame.render_widget(p, area);
        return;
    }
    let list = List::new(items)
        .block(block)
        .highlight_symbol("> ")
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );
    let sel = tui.agenda_sel.min(rows.len() - 1);
    let mut state = ListState::default().with_selected(Some(sel));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_footer(tui: &Tui, frame: &mut Frame, area: Rect) {
    let mut msg_line = Line::from("");
    if let Some(m) = &tui.message {
        msg_line = Line::from(Span::styled(
            m.text.clone(),
            if m.error {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::Green)
            },
        ));
    }
    let hints_text = match tui.focus {
        Focus::Calendar => " calendrier :  flèches/hjkl: ±1j/±7j  [/]: ±1 mois  t: aujourd'hui  W: lun/dim  Entrée ou clic: charger le jour  a: ajouter  Tab/Échap: panneau arbre ",
        Focus::Agenda => " agenda :  j/k/flèches: sélection  Entrée ou clic: charger le jour  Tab/Échap: panneau arbre ",
        Focus::Tree => " Tab: panneau  clic: choisir date/tâche  j/k: nav  h/l:plier/déplier  espace: check  a/A: ajout  r: renommer  e: alias  L/u/m: liens  w: graphe  c: calendrier  g: agenda  C: cochés  O: tri  d/D: supprimer  i: import  t/T: dates  ,/.: jour  s: stat  v: voir  /: filtre  :: palette  ?: aide  q: quitter ",
    };
    let hints = Line::from(Span::styled(hints_text, dim()));
    frame.render_widget(Paragraph::new(vec![msg_line, hints]), area);
}

fn centered_rect(px: u16, py: u16, r: Rect) -> Rect {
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

fn draw_input(tui: &Tui, frame: &mut Frame, prompt: String, buf: &str) {
    let _ = tui;
    let area = centered_rect(60, 18, frame.area());
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(format!(" {prompt} "))
        .borders(Borders::ALL);
    let p = Paragraph::new(Line::from(Span::raw(buf.to_string()))).block(block);
    frame.render_widget(p, area);
    let x = area.x + 1 + buf.chars().count() as u16;
    let y = area.y + 1;
    frame.set_cursor_position((x.min(area.x + area.width - 2), y));
}

fn draw_confirm(frame: &mut Frame, prompt: &str) {
    let area = centered_rect(50, 15, frame.area());
    frame.render_widget(Clear, area);
    let block = Block::default()
        .title(" confirmation ")
        .borders(Borders::ALL);
    let p = Paragraph::new(Line::from(vec![
        Span::raw(format!("{prompt}\n\n")),
        Span::styled("y: oui   n/Échap: non", Style::default().fg(Color::Yellow)),
    ]))
    .block(block);
    frame.render_widget(p, area);
}

fn draw_help(frame: &mut Frame, area: Rect) {
    let rect = centered_rect(70, 80, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(" aide — raccourcis ")
        .borders(Borders::ALL);
    let lines = vec![
        "navigation :  j/k ou ↑/↓  ·  g/G début/fin  ·  Ctrl-d/Ctrl-u page",
        "arbre      :  h/← plier  ·  l/→/Entrée déplier  ·  L armer un lien  ·  Enter (lien armé) applique",
        "tâches     :  espace/x cocher-décocher (propagation auto)",
        "édition    :  a enfant  ·  A racine  ·  r renommer  ·  e alias (vide = supprimer)",
        "liens      :  L armer un lien depuis la sélection  ·  u armer un unlink\n           :  m déplacer la sélection vers un autre parent (Entrée sur la cible)",
        "           :  d supprimer  ·  D supprimer récursivement  ·  i importer un fichier",
        "vues       :  t liste des dates  ·  T aujourd'hui  ·  ,/. jour précédent/suivant\n           :  C masquer les cochés  ·  O tri: nom/id/statut\n           :  w vue graphe du sous-DAG (fig2)  ·  Entrée: voir le nœud dans l'arbre\n           :  tableau de bord : arbre en haut à gauche, agenda en bas à gauche, calendrier à droite\n           :  Tab (ou c) change de panneau  ·  clic sur une date = arbre de ce jour\n           :  calendrier : flèches/hjkl ±1j/±7j, [/] ±1 mois, t aujourd'hui, W lun/dim,\n           :  Entrée charge le jour, a ajoute sous ce jour  ·  agenda : j/k sélection, Entrée charge",
        "           :  v voir un nœud (id/date/alias)  ·  s panneau stat  ·  / filtrer",
        "divers     :  : palette de commandes  ·  R recharger  ·  Échap annule  ·  q quitter",
        "",
        "les nœuds à plusieurs parents sont reliés par des pointillés (··)",
        "[*] = tâche faite un autre jour que la date actuellement affichée",
    ];
    let p = Paragraph::new(
        lines
            .into_iter()
            .map(|l| Line::from(Span::raw(l)))
            .collect::<Vec<_>>(),
    )
    .block(block)
    .wrap(Wrap { trim: true });
    frame.render_widget(p, rect);
}

fn draw_dates(frame: &mut Frame, area: Rect, items: &[String], selected: usize) {
    let rect = centered_rect(40, 60, area);
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .title(" dates (Entrée: choisir, Échap: retour) ")
        .borders(Borders::ALL);
    let list_items: Vec<ListItem> = items.iter().map(|i| ListItem::new(i.clone())).collect();
    let list = List::new(list_items).block(block).highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    );
    let mut state =
        ListState::default().with_selected(Some(selected.min(items.len().saturating_sub(1))));
    frame.render_stateful_widget(list, rect, &mut state);
}

fn draw_palette(frame: &mut Frame, area: Rect, query: &str, selected: usize) {
    let rect = centered_rect(60, 60, area);
    frame.render_widget(Clear, rect);
    let block = Block::default().title(" palette ").borders(Borders::ALL);
    let filtered: Vec<PalCmd> = PalCmd::all()
        .iter()
        .copied()
        .filter(|c| c.label().to_lowercase().contains(&query.to_lowercase()))
        .collect();
    let items: Vec<ListItem> = filtered
        .iter()
        .map(|c| ListItem::new(c.label().to_string()))
        .collect();
    let chunks = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).split(rect);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(":{query}"),
            Style::default().fg(Color::Cyan),
        ))),
        chunks[0],
    );
    let list = List::new(items).block(block).highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    );
    let mut state =
        ListState::default().with_selected(Some(selected.min(filtered.len().saturating_sub(1))));
    frame.render_stateful_widget(list, chunks[1], &mut state);
}
