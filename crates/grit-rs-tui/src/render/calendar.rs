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
    // issue #62 : tâches d'intervalle en cours (○) et jours d'échéance (◆).
    let (spanning_map, due_set) = tui.cal_month_intervals();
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
            let (open, total) = by_date
                .get(&key)
                .map(|s| (s.open, s.total))
                .unwrap_or((0, 0));
            // issue #62 : tâches d'intervalle en cours (○) et jour d'échéance (◆).
            let spanning = spanning_map.get(&key).copied().unwrap_or(0);
            let is_due = due_set.contains(&key);
            // Couleur de remplissage : racine(s) des parents des tâches du
            // jour (feature v2.6.0 conservée en C1, issue #61).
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
            // Points des tâches ouvertes (C1) — remplace le compteur numérique.
            // issue #62 : complétés par ○ (intervalle) et ◆ (échéance).
            if in_month && cell.width >= 2 && cell.height >= 1 {
                let style = DayCellStyle {
                    open,
                    total,
                    num_st,
                    is_cursor: d == cursor,
                    is_today: d == today_d,
                    fill,
                    spanning,
                    is_due,
                };
                draw_day_cell(frame, cell, d, &style);
            } else if !in_month && cell.height >= 2 {
                // Jour hors mois : numéro aligné à droite + marqueurs atténués.
                let num = format!("{:>width$}", d.day(), width = cell.width as usize);
                let mut lines = vec![Line::from(Span::styled(num, num_st))];
                let markers = day_markers(open, spanning, is_due, cell.width as usize, false);
                if !markers.is_empty() {
                    let dimmed: Vec<Span> =
                        markers.into_iter().map(|s| s.style(theme::dim())).collect();
                    lines.push(Line::from(dimmed));
                }
                frame.render_widget(Paragraph::new(lines), cell);
            } else {
                // Repli minimal (cellules minuscules) : numéro seul.
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(format!("{}", d.day()), num_st))),
                    cell,
                );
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
    // issue #62 : tâches d'intervalle en cours (○) et jours d'échéance (◆).
    let (spanning_map, due_set) = tui.cal_week_intervals();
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
        // issue #62 : tâches d'intervalle en cours (○) et jour d'échéance (◆).
        let spanning = spanning_map.get(&key).copied().unwrap_or(0);
        let is_due = due_set.contains(&key);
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
        let mut lines = vec![Line::from(Span::styled(num, num_st))];
        let markers = day_markers(open, spanning, is_due, cell.width as usize, false);
        if !markers.is_empty() {
            lines.push(Line::from(markers));
        }
        frame.render_widget(Paragraph::new(lines).style(fill_st), cell);
    }
}

/// Styles et contenu d'un jour du mois courant dans le calendrier (issue #61,
/// variante C1 : cellules sans bordure).
#[derive(Clone, Copy)]
pub(crate) struct DayCellStyle {
    /// Tâches ouvertes (points ●).
    pub(crate) open: i64,
    /// Total de tâches (fond SURFACE0 si > 0).
    pub(crate) total: i64,
    /// Style de base du numéro (hors-mois géré par l'appelant).
    pub(crate) num_st: Style,
    pub(crate) is_cursor: bool,
    pub(crate) is_today: bool,
    /// Remplissage couleur racines (feature v2.6.0 conservée) : split
    /// diagonal (c1 haut-gauche, c2 bas-droite) appliqué au fond de la cellule.
    pub(crate) fill: Option<(Color, Color)>,
    /// Tâches d'intervalle en cours ce jour (marqueurs ○, issue #62).
    pub(crate) spanning: usize,
    /// Jour d'échéance d'au moins une tâche d'intervalle (marqueur ◆, issue #62).
    pub(crate) is_due: bool,
}

/// Dessine un jour du mois courant SANS bordure (issue #61, variante C1) :
/// numéro aligné à droite, points des tâches ouvertes en dessous, fond
/// SURFACE0 si le jour a des tâches, pilule MAUVE pour aujourd'hui et
/// SURFACE1 + CYAN pour le curseur. Si `fill` est Some((c1, c2)), le fond
/// est coloré en split diagonal (feature v2.6.0) et le texte repasse en BASE
/// pour rester lisible.
pub(crate) fn draw_day_cell(frame: &mut Frame, cell: Rect, d: Date, style: &DayCellStyle) {
    let DayCellStyle {
        open,
        total,
        mut num_st,
        is_cursor,
        is_today,
        fill,
        spanning,
        is_due,
    } = *style;
    // Remplissage couleur racines (prioritaire) : split diagonal sur tout le
    // fond de la cellule (plus de bordure à colorer).
    if let Some((c1, c2)) = fill {
        let buf = frame.buffer_mut();
        let w = cell.width.max(1) as f32;
        let h = cell.height.max(1) as f32;
        for y in cell.y..cell.y + cell.height {
            for x in cell.x..cell.x + cell.width {
                let tx = (x - cell.x) as f32 / (w - 1.0).max(1.0);
                let ty = (y - cell.y) as f32 / (h - 1.0).max(1.0);
                let color = if tx + ty < 1.0 { c1 } else { c2 };
                buf[(x, y)].set_bg(color);
            }
        }
        // texte lisible sur fond coloré
        num_st = Style::default()
            .fg(theme::BASE())
            .add_modifier(num_st.add_modifier);
    }
    // Pilules : aujourd'hui (MAUVE) et curseur (SURFACE1 + CYAN) priment sur
    // le style de base.
    if is_today {
        num_st = Style::default()
            .fg(theme::BASE())
            .bg(theme::MAUVE())
            .add_modifier(Modifier::BOLD);
    } else if is_cursor {
        num_st = Style::default()
            .fg(theme::CYAN())
            .bg(theme::SURFACE1())
            .add_modifier(Modifier::BOLD);
    }
    // Numéro aligné à droite.
    let num = format!("{}", d.day());
    let pad = (cell.width as usize).saturating_sub(num.chars().count());
    let mut lines = vec![Line::from(vec![
        Span::raw(" ".repeat(pad)),
        Span::styled(num, num_st),
    ])];
    // Marqueurs du jour : ● tâches directes ouvertes, ○ tâches d'intervalle
    // en cours, ◆ jour d'échéance (issue #62).
    if cell.height >= 2 && (open > 0 || spanning > 0 || is_due) {
        let markers = day_markers(open, spanning, is_due, cell.width as usize, fill.is_some());
        if !markers.is_empty() {
            lines.push(Line::from(markers));
        }
    }
    // Fond subtil C1 pour les jours avec tâches (hors pilules et remplissage
    // racines, qui priment).
    let base = if fill.is_none() && total > 0 && !is_today && !is_cursor {
        Style::default().bg(theme::SURFACE0())
    } else {
        Style::default()
    };
    frame.render_widget(Paragraph::new(lines).style(base), cell);
}

/// Issue #62 : compose la ligne de marqueurs d'un jour dans la limite de
/// `budget` colonnes — ● tâches directes ouvertes (vert), ○ tâches
/// d'intervalle en cours (bleu), ◆ jour d'échéance (mauve). Sur fond de
/// remplissage racines (`on_fill`), le texte repasse en BASE pour rester
/// lisible. Les compteurs > 3 sont condensés en « ●●●+n ».
fn day_markers(
    open: i64,
    spanning: usize,
    is_due: bool,
    budget: usize,
    on_fill: bool,
) -> Vec<Span<'static>> {
    let mut out: Vec<Span> = Vec::new();
    let mut used = 0usize;
    if open > 0 && used < budget {
        let dots = if open <= 3 {
            "●".repeat(open as usize)
        } else {
            format!("{}+{}", "●".repeat(3), open - 3)
        };
        let take: String = dots.chars().take(budget - used).collect();
        used += take.chars().count();
        let st = if on_fill {
            Style::default()
                .fg(theme::BASE())
                .add_modifier(Modifier::DIM)
        } else {
            Style::default()
                .fg(theme::GREEN())
                .add_modifier(Modifier::DIM)
        };
        out.push(Span::styled(take, st));
    }
    if spanning > 0 && used < budget {
        let circles = if spanning <= 3 {
            "○".repeat(spanning)
        } else {
            format!("{}+{}", "○".repeat(3), spanning - 3)
        };
        let take: String = circles.chars().take(budget - used).collect();
        used += take.chars().count();
        let st = if on_fill {
            Style::default()
                .fg(theme::BASE())
                .add_modifier(Modifier::DIM)
        } else {
            Style::default()
                .fg(theme::BLUE())
                .add_modifier(Modifier::DIM)
        };
        out.push(Span::styled(take, st));
    }
    if is_due && used < budget {
        let st = if on_fill {
            Style::default().fg(theme::BASE())
        } else {
            Style::default().fg(theme::MAUVE())
        };
        out.push(Span::styled("◆".to_string(), st));
    }
    out
}
