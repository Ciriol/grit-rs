//! ratatui rendering for the TUI.

use std::collections::HashMap;

use chrono::{Datelike, Duration, NaiveDate};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};
use ratatui::Frame;

use crate::model::{today, Status, DAY_START_OFFSET_HOURS};
use crate::store::DateStat;
use crate::t;
use crate::text;
use crate::tui::state::{AgendaItem, Focus, Mode, PalCmd, Tui};
use crate::tui::theme;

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
        Mode::Settings { .. } => draw_settings(tui, frame, area),
        Mode::Dates { items, selected } => draw_dates(frame, area, items, *selected),
        Mode::Palette { query, selected } => draw_palette(frame, area, query, *selected),
        Mode::Normal | Mode::Graph { .. } => {}
    }
}

fn draw_header(tui: &Tui, frame: &mut Frame, area: Rect) {
    let h = Layout::horizontal([Constraint::Min(10), Constraint::Length(46)]).split(area);
    let view_node = tui.graph.get(tui.view_id);
    let mut left = vec![Span::styled(
        format!("{} grit-rs ", theme::ICON_LOGO),
        Style::default()
            .fg(theme::BASE())
            .bg(theme::MAUVE())
            .add_modifier(Modifier::BOLD),
    )];
    if let Some(n) = view_node {
        let st = tui.graph.status(n.id);
        left.push(Span::styled(
            format!("{} ", st.checkbox()),
            theme::status_style(st),
        ));
        left.push(Span::styled(
            n.name.clone(),
            Style::default().add_modifier(Modifier::BOLD),
        ));
        left.push(Span::styled(
            format!(" {}", text::id_label(n)),
            theme::dim(),
        ));
    } else {
        left.push(Span::styled(format!(" {}", tui.view), Style::default()));
    }
    frame.render_widget(Paragraph::new(Line::from(left)), h[0]);

    let mut right_spans = Vec::new();
    if let Some(f) = &tui.filter {
        right_spans.push(Span::styled(
            format!("{} ", t!("tui-filter", "f" => f)),
            Style::default().fg(theme::MAUVE()),
        ));
    }
    if let Some(a) = &tui.armed {
        right_spans.push(Span::styled(
            format!("{a:?}"),
            Style::default().fg(theme::MAUVE()),
        ));
    }
    right_spans.push(Span::styled(
        format!(" {} ", tui.focus.name()),
        Style::default().fg(theme::BLUE()),
    ));
    right_spans.push(Span::styled(
        t!(
            "tui-sort",
            "mode" => format!("{:?}", tui.sort_mode),
            "hidden" => if tui.hide_completed {
                t!("tui-sort-hidden")
            } else {
                String::new()
            }
        ),
        theme::dim(),
    ));
    right_spans.push(Span::styled(t!("tui-hint-help-quit"), theme::dim()));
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

fn cell_style(tui: &Tui, c: &crate::graphviz::Cell, sel: Option<crate::model::NodeId>) -> Style {
    use crate::model::Status;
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
        .title(Line::from(vec![
            icon_chip(theme::ICON_GRAPH, theme::MAUVE()),
            Span::raw(format!(
                " {}",
                t!("tui-graph-title", "root" => tui.graph_root)
            )),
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
    let block = Block::default()
        .title(Line::from(vec![
            icon_chip(theme::ICON_STAT, theme::BLUE()),
            Span::raw(format!(" {}", t!("tui-stat-title"))),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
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
    }
    frame.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true }),
        area,
    );
}

/// Badge d'icône « grossi » : glyphe sombre sur fond de couleur pleine.
fn icon_chip(icon: &str, accent: ratatui::style::Color) -> ratatui::text::Span<'static> {
    Span::styled(
        format!(" {icon} "),
        Style::default()
            .fg(theme::BASE())
            .bg(accent)
            .add_modifier(Modifier::BOLD),
    )
}

fn pane_block(
    icon: &str,
    accent: ratatui::style::Color,
    title: String,
    focused: bool,
) -> Block<'static> {
    Block::default()
        .title(Line::from(vec![
            icon_chip(icon, accent),
            Span::styled(
                format!(" {title}"),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(if focused {
            Style::default().fg(theme::BLUE())
        } else {
            Style::default().fg(theme::SURFACE1())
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
    let kinds = tui.cal_month_kinds();
    let mut kinds_by_date: HashMap<String, &crate::store::DateParentKinds> = HashMap::new();
    for k in &kinds {
        kinds_by_date.insert(k.date.clone(), k);
    }
    let anchor = Tui::month_anchor(cursor, week_monday);
    let today_d = NaiveDate::parse_from_str(&today(), "%Y-%m-%d").unwrap();
    let title = t!(
        "tui-calendar-title",
        "month" => crate::i18n::t(&format!("month-{}", cursor.month0() + 1)),
        "year" => cursor.year()
    );
    let block = pane_block(
        theme::ICON_CALENDAR,
        theme::CYAN(),
        title,
        tui.focus == Focus::Calendar,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    tui.cal_cells.clear();
    if inner.width < 7 || inner.height < 2 {
        return;
    }
    let mut days: Vec<String> = (0..7)
        .map(|i| crate::i18n::t(&format!("day-{i}")))
        .collect();
    if !week_monday {
        days.rotate_right(1);
    }
    let head = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    };
    let hcols = Layout::horizontal([Constraint::Ratio(1, 7); 7]).split(head);
    for (i, d) in days.iter().enumerate() {
        frame.render_widget(
            Paragraph::new(d.clone())
                .alignment(Alignment::Center)
                .style(theme::dim()),
            hcols[i],
        );
    }
    let grid = Rect {
        x: inner.x,
        y: inner.y + 1,
        width: inner.width,
        height: inner.height.saturating_sub(1),
    };
    // Chaque jour est un carré visuel : les cellules de terminal sont ~1:2
    // (largeur:hauteur), donc un carré fait cell_w colonnes et cell_w/2
    // lignes (min 3). Le nombre de semaines dépend de la hauteur disponible
    // (6 max, un mois tient en 6 semaines) et la grille est centrée
    // verticalement pour ne pas rester compactée en haut du panneau.
    let cell_w = (grid.width / 7).max(1);
    let cell_h = ((cell_w / 2).max(3) as u16).min(grid.height.max(1));
    let weeks = ((grid.height / cell_h) as usize).clamp(1, 6);
    let total_h = cell_h * weeks as u16;
    let pad = grid.height.saturating_sub(total_h) / 2;
    let grid = Rect {
        y: grid.y + pad,
        height: total_h,
        ..grid
    };
    let row_constraints: Vec<Constraint> = (0..weeks).map(|_| Constraint::Length(cell_h)).collect();
    let rows = Layout::vertical(row_constraints).split(grid);
    for week in 0..weeks {
        let cols = Layout::horizontal([Constraint::Ratio(1, 7); 7]).split(rows[week]);
        for dow in 0..7usize {
            let d = anchor + Duration::days((week * 7 + dow) as i64);
            let cell = cols[dow];
            tui.cal_cells.push((cell, d));
            let in_month = d.month() == cursor.month() && d.year() == cursor.year();
            let mut num_st = Style::default();
            if !in_month {
                num_st = num_st.fg(theme::OVERLAY());
            }
            if d == today_d {
                num_st = num_st.fg(theme::CYAN()).add_modifier(Modifier::BOLD);
            }
            if d == cursor {
                num_st = num_st.bg(theme::SURFACE0()).add_modifier(Modifier::BOLD);
            }
            let key = d.format("%Y-%m-%d").to_string();
            // Compteur : uniquement les tâches restantes (ouvertes).
            let (counter, counter_st) = match by_date.get(&key) {
                Some(s) if s.total > 0 => (
                    format!("{}", s.open),
                    if s.open > 0 {
                        Style::default().fg(theme::YELLOW())
                    } else {
                        Style::default().fg(theme::GREEN())
                    },
                ),
                _ => (String::new(), Style::default()),
            };
            let cnt_st = if in_month { counter_st } else { theme::dim() };
            // Couleur du carré : racine(s) des parents des tâches du jour.
            // Une seule sorte de racine -> couleur unie ; date + sans date ->
            // split diagonal (deux couleurs).
            let fill = match (by_date.get(&key), kinds_by_date.get(&key)) {
                (Some(s), Some(k)) if s.total > 0 => {
                    if k.date_root && k.undated_root {
                        Some((theme::DATE_ROOT(), theme::UNDATED_ROOT()))
                    } else if k.date_root {
                        Some((theme::DATE_ROOT(), theme::DATE_ROOT()))
                    } else if k.undated_root {
                        Some((theme::UNDATED_ROOT(), theme::UNDATED_ROOT()))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if in_month && cell.width >= 3 && cell.height >= 3 {
                let style = DayCellStyle {
                    counter: &counter,
                    num_st,
                    cnt_st,
                    is_cursor: d == cursor,
                    is_today: d == today_d,
                    fill,
                };
                draw_day_box(frame, cell, d, &style);
            } else if !in_month && cell.height >= 3 {
                // Jour hors mois : pas de cadre, numéro à gauche et compteur à
                // droite sur la ligne du milieu, atténués (alignés sur les
                // numéros des jours encadrés).
                let mid = Rect {
                    x: cell.x,
                    y: cell.y + cell.height / 2,
                    width: cell.width,
                    height: 1,
                };
                let num = format!("{:2}", d.day());
                let mut spans = vec![Span::styled(num.clone(), num_st)];
                let cw = counter.chars().count();
                if cw > 0 {
                    let pad = (cell.width as usize).saturating_sub(num.chars().count() + cw);
                    spans.push(Span::raw(" ".repeat(pad)));
                    spans.push(Span::styled(counter, cnt_st));
                }
                frame.render_widget(Paragraph::new(Line::from(spans)), mid);
            } else {
                // Repli plat (petits terminaux) : numéro en haut à gauche,
                // compteur en dessous.
                let mut lines = vec![Line::from(Span::styled(format!("{:2}", d.day()), num_st))];
                if cell.height >= 2 {
                    lines.push(Line::from(Span::styled(counter, cnt_st)));
                }
                frame.render_widget(Paragraph::new(lines), cell);
            }
        }
    }
}

/// Dessine un jour du mois courant sous forme de carré : bordure arrondie
/// (CYAN pour aujourd'hui, BLUE pour le curseur, SURFACE1 sinon), numéro du
/// jour en haut à gauche à l'intérieur du carré, compteur de tâches
/// restantes centré au milieu. Le fond intérieur est rempli (SURFACE0) pour
/// le curseur. Si `fill` est Some((c1, c2)), le carré est coloré de la
/// couleur des racines parentes des tâches du jour : bordure et fond en c1
/// si c1 == c2, sinon split diagonal (triangle haut-gauche en c1, triangle
/// bas-droite en c2) ; le texte repasse en BASE pour rester lisible.
/// Styles et contenu d'un jour du mois courant dans le calendrier.
struct DayCellStyle<'a> {
    counter: &'a str,
    num_st: Style,
    cnt_st: Style,
    is_cursor: bool,
    is_today: bool,
    fill: Option<(Color, Color)>,
}

fn draw_day_box(frame: &mut Frame, cell: Rect, d: NaiveDate, style: &DayCellStyle) {
    let DayCellStyle {
        counter,
        mut num_st,
        mut cnt_st,
        is_cursor,
        is_today,
        fill,
    } = *style;
    let border_st = if is_cursor {
        Style::default().fg(theme::BLUE())
    } else if is_today {
        Style::default().fg(theme::CYAN())
    } else {
        Style::default().fg(theme::SURFACE1())
    };
    let day_box = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(match fill {
            Some((c1, _)) => Style::default().fg(c1),
            None => border_st,
        });
    let inner = day_box.inner(cell);
    frame.render_widget(day_box, cell);
    if let Some((c1, c2)) = fill {
        // Colorie le carré cellule par cellule : triangle "haut-gauche"
        // (x/w + y/h < 1) en c1, triangle "bas-droite" en c2. La bordure
        // prend la couleur en fg, l'intérieur en bg.
        let buf = frame.buffer_mut();
        let w = cell.width.max(1) as f32;
        let h = cell.height.max(1) as f32;
        for y in cell.y..cell.y + cell.height {
            for x in cell.x..cell.x + cell.width {
                let tx = (x - cell.x) as f32 / (w - 1.0).max(1.0);
                let ty = (y - cell.y) as f32 / (h - 1.0).max(1.0);
                let color = if tx + ty < 1.0 { c1 } else { c2 };
                let c = &mut buf[(x, y)];
                let is_border = x == cell.x
                    || x == cell.x + cell.width - 1
                    || y == cell.y
                    || y == cell.y + cell.height - 1;
                if is_border {
                    c.set_fg(color);
                } else {
                    c.set_bg(color);
                }
            }
        }
        // texte lisible sur fond coloré (fg BASE, sans aucun bg : celui du
        // curseur poserait SURFACE0 par-dessus le remplissage)
        num_st = Style::default()
            .fg(theme::BASE())
            .add_modifier(num_st.add_modifier);
        cnt_st = Style::default()
            .fg(theme::BASE())
            .add_modifier(cnt_st.add_modifier);
    }
    let num = format!("{}", d.day());
    let num_w = num.chars().count();
    let iw = inner.width as usize;
    let ih = inner.height as usize;
    let cw = counter.chars().count();
    let mut lines: Vec<Line> = Vec::new();
    if ih == 1 {
        // Une seule ligne intérieure : numéro à gauche, compteur centré
        // au milieu du carré (collé au numéro s'il manque de place).
        let mut spans = vec![Span::styled(num, num_st)];
        if cw > 0 {
            let start = ((iw.saturating_sub(cw)) / 2).max(num_w + 1);
            if start + cw <= iw {
                spans.push(Span::raw(" ".repeat(start - num_w)));
                spans.push(Span::styled(counter.to_string(), cnt_st));
            } else if num_w + cw <= iw {
                spans.push(Span::styled(counter.to_string(), cnt_st));
            }
        }
        lines.push(Line::from(spans));
    } else {
        // Numéro en haut à gauche, compteur centré verticalement.
        lines.push(Line::from(Span::styled(num, num_st)));
        let mid = ih / 2;
        while lines.len() < mid {
            lines.push(Line::default());
        }
        if cw > 0 {
            let pad = (iw.saturating_sub(cw)) / 2;
            let mut spans = vec![Span::raw(" ".repeat(pad))];
            spans.push(Span::styled(counter.to_string(), cnt_st));
            lines.push(Line::from(spans));
        } else {
            lines.push(Line::default());
        }
    }
    let base = if is_cursor && fill.is_none() {
        Style::default().bg(theme::SURFACE0())
    } else {
        Style::default()
    };
    frame.render_widget(Paragraph::new(lines).style(base), inner);
}

fn draw_agenda_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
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
                let dow = crate::i18n::t(&format!("day-{wd}"));
                // étiquette relative vs aujourd'hui
                let today_d = NaiveDate::parse_from_str(&today(), "%Y-%m-%d").unwrap();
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

fn draw_footer(tui: &Tui, frame: &mut Frame, area: Rect) {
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
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme::SURFACE1()));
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

/// Settings overlay (key `S` / `:settings`): one row per setting, the
/// selected row is highlighted; Enter/space/←/→ activates (cycles, toggles
/// or runs the action), Esc/q/S closes.
fn draw_settings(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let rect = centered_rect(72, 62, area);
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

fn draw_help(frame: &mut Frame, area: Rect) {
    let rect = centered_rect(92, 92, area);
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
                ("g/G", "tui-help-nav-top"),
                ("Ctrl-d/Ctrl-u", "tui-help-nav-page"),
                ("Tab / c", "tui-help-nav-pane"),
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
                ("w", "tui-help-view-graph"),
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
                format!(" {}", crate::i18n::t(title_key)),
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
                    Span::raw(crate::i18n::t(desc_key)),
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

fn draw_dates(frame: &mut Frame, area: Rect, items: &[String], selected: usize) {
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

fn draw_palette(frame: &mut Frame, area: Rect, query: &str, selected: usize) {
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
