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
        "date" => date::format_date(&tui.cal_cursor).unwrap_or_default()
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
            AgendaItem::Date(d) => {
                let day = d.day.as_str();
                // jour de la semaine (day-0 = lundi .. day-6 = dimanche)
                let wd = date::parse_date(day)
                    .map(|dd| dd.weekday().number_days_from_monday())
                    .unwrap_or(0);
                let dow = grit_rs_core::i18n::t(&format!("day-{wd}"));
                // étiquette relative vs aujourd'hui
                let today_d = date::parse_date(&today_or_utc()).expect("today() is a valid date");
                let rel = match date::parse_date(day) {
                    Some(dd) if dd == today_d => t!("tui-agenda-today"),
                    Some(dd) if dd == today_d + Duration::days(1) => t!("tui-agenda-tomorrow"),
                    Some(dd) if dd == today_d - Duration::days(1) => t!("tui-agenda-yesterday"),
                    _ => String::new(),
                };
                // les racines dates prennent la couleur dédiée (gras conservé)
                let date_st = Style::default()
                    .fg(theme::DATE_ROOT())
                    .add_modifier(Modifier::BOLD);
                let dow_span = Span::styled(format!("{dow} "), theme::dim());
                let date_span = Span::styled(format!("{day} "), date_st);
                // issue #62 : marqueur « (échéance) » sur le jour Y.
                let due_span = if d.is_due {
                    Span::styled(
                        format!("{} ", t!("tui-agenda-due-mark")),
                        Style::default().fg(theme::MAUVE()),
                    )
                } else {
                    Span::raw("")
                };
                // issue #62 : annotation des tâches d'intervalle en cours
                // (jours strictement intermédiaires) : « dont N en cours
                // (échéance JJ/MM) · #id ».
                let ann_span = if d.spanning.is_empty() {
                    Span::raw("")
                } else {
                    let mut s = t!("tui-agenda-ongoing", "count" => d.spanning.len());
                    for task in &d.spanning {
                        s.push_str(&format!(
                            " {} · #{}",
                            t!("tui-agenda-due-at", "date" => short_date(&task.due)),
                            task.id
                        ));
                    }
                    Span::styled(s, theme::dim())
                };
                let meeting_span = if d.meetings.is_empty() {
                    Span::raw("")
                } else {
                    let mut text = String::new();
                    for meeting in &d.meetings {
                        let time = match (&meeting.start, &meeting.end) {
                            (Some(start), Some(end)) => {
                                format!("{}–{}", short_time(start), short_time(end))
                            }
                            (Some(start), None) => short_time(start),
                            (None, Some(end)) => short_time(end),
                            (None, None) => String::new(),
                        };
                        text.push_str(&format!(
                            " {} {} · {} · #{}",
                            t!("tui-agenda-meeting"),
                            time,
                            meeting.name,
                            meeting.id
                        ));
                    }
                    Span::styled(text, theme::dim())
                };
                let rel_span = Span::styled(
                    if rel.is_empty() {
                        String::new()
                    } else {
                        format!("({rel}) ")
                    },
                    Style::default().fg(theme::MAUVE()),
                );
                match &d.direct {
                    Some(r) => {
                        let st = if r.open > 0 {
                            Style::default().fg(theme::YELLOW())
                        } else {
                            Style::default().fg(theme::GREEN())
                        };
                        // barre de progression ▰▱ sur 5 cellules
                        let done = r.total - r.open;
                        let filled = if r.total > 0 {
                            ((done * 5 + r.total - 1) / r.total).clamp(0, 5) as usize
                        } else {
                            0
                        };
                        let bar = format!("{}{}", "▰".repeat(filled), "▱".repeat(5 - filled));
                        // Issue #61 : barre et compteur en dim, alignés à droite.
                        let meta_st = st.add_modifier(Modifier::DIM);
                        let count = format!(" {}/{}", r.open, r.total);
                        // 2 colonnes réservées au symbole de surbrillance (« > »)
                        // de la List ; en panneau étroit le préfixe est raccourci
                        // (issue #60b/#61) : le suffixe relatif saute en premier,
                        // puis l'annotation d'intervalle.
                        let mut prefix = vec![
                            dow_span,
                            date_span,
                            due_span,
                            ann_span,
                            meeting_span,
                            rel_span,
                        ];
                        let fixed = 1 + bar.chars().count() + count.chars().count();
                        let avail = (inner.width as usize).saturating_sub(2 + fixed);
                        let prefix_w = fit_prefix(&mut prefix, avail);
                        let pad = (inner.width as usize).saturating_sub(
                            2 + prefix_w + bar.chars().count() + count.chars().count(),
                        );
                        prefix.push(Span::raw(" ".repeat(pad)));
                        prefix.push(Span::styled(bar, meta_st));
                        prefix.push(Span::styled(count, meta_st));
                        list_items.push(ListItem::new(Line::from(prefix)));
                    }
                    None => {
                        // Jour sans nœud date (intervalle uniquement, issue #62) :
                        // ligne d'annotation seule, sans barre ni compteur. En
                        // panneau étroit, le suffixe relatif saute en premier
                        // puis l'annotation est tronquée (« … ») plutôt que
                        // sautée : c'est l'information porteuse de la ligne.
                        let mut prefix = vec![dow_span, date_span, due_span, rel_span];
                        let mut ann = ann_span;
                        let ann_w = Line::from(vec![ann.clone()]).width();
                        let fixed_w = Line::from(prefix.clone()).width();
                        let avail = (inner.width as usize).saturating_sub(2 + fixed_w);
                        if ann_w > avail && !rel.is_empty() {
                            prefix.pop(); // le suffixe relatif saute en premier
                        }
                        let fixed_w = Line::from(prefix.clone()).width();
                        let avail = (inner.width as usize).saturating_sub(2 + fixed_w);
                        if Line::from(vec![ann.clone()]).width() > avail {
                            let mut truncated = String::new();
                            for c in ann.content.chars() {
                                let candidate = format!("{truncated}{c}");
                                if Line::from(Span::raw(candidate.clone())).width()
                                    > avail.saturating_sub(1)
                                {
                                    break;
                                }
                                truncated = candidate;
                            }
                            ann.content = format!("{truncated}…").into();
                        }
                        prefix.push(ann);
                        list_items.push(ListItem::new(Line::from(prefix)));
                    }
                }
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
