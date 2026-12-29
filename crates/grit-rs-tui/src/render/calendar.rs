//! Panneau calendrier (semaine) à droite du dashboard.

use super::*;
use grit_rs_core::date::{self, Date};

pub(crate) fn draw_calendar_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let cursor = tui.cal_cursor;
    let week_monday = tui.week_monday;
    let stats = tui.cal_month_stats();
    let mut by_date: HashMap<String, &DateStat> = HashMap::new();
    for s in &stats {
        by_date.insert(s.date.clone(), s);
    }
    let kinds = tui.cal_month_kinds();
    let mut kinds_by_date: HashMap<String, &grit_rs_core::store::DateParentKinds> = HashMap::new();
    for k in &kinds {
        kinds_by_date.insert(k.date.clone(), k);
    }
    let anchor = Tui::month_anchor(cursor, week_monday);
    let today_d = date::parse_date(&today()).expect("today() is a valid date");
    let title = t!(
        "tui-calendar-title",
        "month" => grit_rs_core::i18n::t(&format!("month-{}", cursor.month() as u8)),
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
        .map(|i| grit_rs_core::i18n::t(&format!("day-{i}")))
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
            let key = date::format_date(&d).to_string();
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

/// Bande « 1 semaine » (issue #60 variante N1) : remplace le calendrier
/// mensuel sous ~90 cols. 7 cellules (lun..dim selon week_start) avec le
/// numéro du jour aligné à droite, les points des tâches ouvertes (style C1
/// de l'issue #61, fond SURFACE0 si le jour a des tâches) et les pilules
/// aujourd'hui (MAUVE) / curseur (SURFACE1 + CYAN). Pousse les cellules dans
/// tui.cal_cells pour le hit-testing souris (clear d'abord : en mode étroit
/// les cellules du mois ne sont plus dessinées).
pub(crate) fn draw_week_strip(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let cursor = tui.cal_cursor;
    let week_monday = tui.week_monday;
    let stats = tui.cal_week_stats();
    let mut by_date: HashMap<String, &DateStat> = HashMap::new();
    for s in &stats {
        by_date.insert(s.date.clone(), s);
    }
    let week_start = Tui::week_anchor(cursor, week_monday);
    let today_d = date::parse_date(&today()).expect("today() is a valid date");
    let title = format!(
        "{} → {}",
        date::format_date(&week_start),
        date::format_date(&(week_start + Duration::days(6)))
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
        .map(|i| grit_rs_core::i18n::t(&format!("day-{i}")))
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
    let cols = Layout::horizontal([Constraint::Ratio(1, 7); 7]).split(grid);
    for dow in 0..7usize {
        let d = week_start + Duration::days(dow as i64);
        let cell = cols[dow];
        tui.cal_cells.push((cell, d));
        let key = date::format_date(&d).to_string();
        let (open, total) = by_date
            .get(&key)
            .map(|s| (s.open, s.total))
            .unwrap_or((0, 0));
        let in_month = d.month() == cursor.month() && d.year() == cursor.year();
        let mut num_st = if in_month {
            Style::default()
        } else {
            theme::dim()
        };
        if d == today_d {
            num_st = Style::default()
                .fg(theme::BASE())
                .bg(theme::MAUVE())
                .add_modifier(Modifier::BOLD);
        } else if d == cursor {
            num_st = Style::default()
                .fg(theme::CYAN())
                .bg(theme::SURFACE1())
                .add_modifier(Modifier::BOLD);
        }
        let fill_st = if total > 0 && d != today_d && d != cursor {
            Style::default().bg(theme::SURFACE0())
        } else {
            Style::default()
        };
        let num = format!("{:>width$}", d.day(), width = cell.width as usize);
        let dots = if open == 0 {
            String::new()
        } else if open <= 3 {
            "●".repeat(open as usize)
        } else {
            format!("{}+{}", "●".repeat(3), open - 3)
        };
        let lines = vec![
            Line::from(Span::styled(num, num_st)),
            Line::from(Span::styled(
                dots,
                Style::default()
                    .fg(theme::GREEN())
                    .add_modifier(Modifier::DIM),
            )),
        ];
        frame.render_widget(Paragraph::new(lines).style(fill_st), cell);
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
pub(crate) struct DayCellStyle<'a> {
    counter: &'a str,
    num_st: Style,
    cnt_st: Style,
    is_cursor: bool,
    is_today: bool,
    fill: Option<(Color, Color)>,
}

pub(crate) fn draw_day_box(frame: &mut Frame, cell: Rect, d: Date, style: &DayCellStyle) {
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
