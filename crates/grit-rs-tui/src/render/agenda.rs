//! Panneau agenda (tâches du jour / de la sélection).

use super::*;
use grit_rs_core::date;

pub(crate) fn draw_agenda_pane(tui: &mut Tui, frame: &mut Frame, area: Rect) {
    let items = tui.agenda_items();
    let date_count = items
        .iter()
        .filter(|it| matches!(it, AgendaItem::Date(_)))
        .count();
    let title = t!(
        "tui-agenda-title",
        "count" => date_count,
        "date" => date::format_date(&tui.cal_cursor).to_string()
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
                // Issue #61 : métadonnées en retrait — barre et compteur en
                // dim, alignés à droite du panneau pour garder le focus sur
                // les titres.
                let meta_st = st.add_modifier(Modifier::DIM);
                let count = format!(" {}/{}", r.open, r.total);
                let name_span = Span::styled(
                    format!("{} ", r.name),
                    Style::default()
                        .fg(theme::UNDATED_ROOT())
                        .add_modifier(Modifier::BOLD),
                );
                let id_span = Span::styled(format!("({}) ", r.id), theme::dim());
                // 2 colonnes réservées au symbole de surbrillance (« > ») de la
                // List ; en panneau étroit le préfixe est raccourci pour garder
                // la barre et le compteur visibles (issue #60b/#61).
                let mut prefix = vec![name_span, id_span];
                let fixed = 1 + bar.chars().count() + count.chars().count();
                let avail = (inner.width as usize).saturating_sub(2 + fixed);
                let prefix_w = fit_prefix(&mut prefix, avail);
                let pad = (inner.width as usize)
                    .saturating_sub(2 + prefix_w + bar.chars().count() + count.chars().count());
                prefix.push(Span::raw(" ".repeat(pad)));
                prefix.push(Span::styled(bar, meta_st));
                prefix.push(Span::styled(count, meta_st));
                list_items.push(ListItem::new(Line::from(prefix)));
            }
            AgendaItem::Date(r) => {
                let st = if r.open > 0 {
                    Style::default().fg(theme::YELLOW())
                } else {
                    Style::default().fg(theme::GREEN())
                };
                // jour de la semaine (day-0 = lundi .. day-6 = dimanche)
                let wd = date::parse_date(&r.date)
                    .map(|d| d.weekday().number_days_from_monday())
                    .unwrap_or(0);
                let dow = grit_rs_core::i18n::t(&format!("day-{wd}"));
                // étiquette relative vs aujourd'hui
                let today_d = date::parse_date(&today()).expect("today() is a valid date");
                let rel = match date::parse_date(&r.date) {
                    Some(d) if d == today_d => t!("tui-agenda-today"),
                    Some(d) if d == today_d + Duration::days(1) => t!("tui-agenda-tomorrow"),
                    Some(d) if d == today_d - Duration::days(1) => t!("tui-agenda-yesterday"),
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
                // Issue #61 : barre et compteur en dim, alignés à droite.
                let meta_st = st.add_modifier(Modifier::DIM);
                let count = format!(" {}/{}", r.open, r.total);
                let dow_span = Span::styled(format!("{dow} "), theme::dim());
                let date_span = Span::styled(format!("{} ", r.date), date_st);
                let rel_span = Span::styled(
                    if rel.is_empty() {
                        String::new()
                    } else {
                        format!("({rel}) ")
                    },
                    Style::default().fg(theme::MAUVE()),
                );
                // 2 colonnes réservées au symbole de surbrillance (« > ») de la
                // List ; en panneau étroit le préfixe est raccourci (le suffixe
                // « (aujourd'hui) » saute en premier) pour garder barre et
                // compteur visibles (issue #60b/#61).
                let mut prefix = vec![dow_span, date_span, rel_span];
                let fixed = 1 + bar.chars().count() + count.chars().count();
                let avail = (inner.width as usize).saturating_sub(2 + fixed);
                let prefix_w = fit_prefix(&mut prefix, avail);
                let pad = (inner.width as usize)
                    .saturating_sub(2 + prefix_w + bar.chars().count() + count.chars().count());
                prefix.push(Span::raw(" ".repeat(pad)));
                prefix.push(Span::styled(bar, meta_st));
                prefix.push(Span::styled(count, meta_st));
                list_items.push(ListItem::new(Line::from(prefix)));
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

/// Issue #60b/#61 : ajuste le préfixe d'une ligne d'agenda pour laisser la
/// place à la barre et au compteur dans un panneau étroit. Les spans de fin
/// (moins importants) sont retirés un à un, puis le span restant est tronqué
/// avec « … ». Renvoie la largeur du préfixe ajusté.
fn fit_prefix(spans: &mut Vec<Span>, avail: usize) -> usize {
    let width = |s: &[Span]| Line::from(s.to_vec()).width();
    while spans.len() > 1 && width(spans) > avail {
        spans.pop();
    }
    if spans.len() == 1 && width(spans) > avail {
        let last = spans.last_mut().expect("un span");
        let target = avail.saturating_sub(1); // 1 colonne pour « … »
        let mut truncated = String::new();
        for c in last.content.chars() {
            let candidate = format!("{truncated}{c}");
            if Line::from(Span::raw(candidate.clone())).width() > target {
                break;
            }
            truncated = candidate;
        }
        last.content = format!("{truncated}…").into();
    }
    width(spans)
}
