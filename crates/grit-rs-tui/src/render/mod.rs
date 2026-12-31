//! ratatui rendering for the TUI, découpé par panneau (un fichier par écran).

pub(crate) mod agenda;
pub(crate) mod calendar;
pub(crate) mod dashboard;
pub(crate) mod footer;
pub(crate) mod graph;
pub(crate) mod help;
pub(crate) mod overlays;
pub(crate) mod settings;
pub(crate) mod stat;
pub(crate) mod tree;

use std::collections::HashMap;

use grit_rs_core::date::{Duration, today_or_utc};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

use crate::state::{AgendaItem, Focus, Mod, Mode, PalCmd, Tui};
use crate::theme;
use grit_rs_core::model::{DAY_START_OFFSET_HOURS, GritGraphExt, LinkRole, Status, is_date_node};
use grit_rs_core::store::DateStat;
use grit_rs_core::t;
use grit_rs_core::text;

/// draw (see source).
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
        graph::draw_graph(tui, frame, main);
    } else {
        dashboard::draw_dashboard(tui, frame, main);
    }

    footer::draw_footer(tui, frame, chunks[2]);

    match &tui.mode {
        Mode::Input(st) => overlays::draw_input(tui, frame, st.prompt.clone(), &st.buf, st.cursor),
        Mode::Confirm(st) => overlays::draw_confirm(frame, &st.prompt),
        Mode::Help => help::draw_help(frame, area),
        // settings is a mod: drawn over the main area so the header (with the
        // active mod tab) stays visible
        Mode::Settings { .. } => settings::draw_settings(tui, frame, main),
        Mode::Dates { items, selected } => overlays::draw_dates(frame, area, items, *selected),
        Mode::Palette { query, selected } => overlays::draw_palette(frame, area, query, *selected),
        Mode::Normal | Mode::Graph { .. } => {}
    }
}

/// Issue #60 (variante H2) : filtre les spans de la zone droite du header à la
/// largeur disponible en retirant ceux de queue (aide → tri → focus → armé →
/// filtre) — jamais de coupure en plein span, comme `fit_hints` pour le footer.
fn fit_header_right(mut spans: Vec<Span>, max_w: usize) -> Vec<Span> {
    while !spans.is_empty() && Line::from(spans.clone()).width() > max_w {
        spans.pop();
    }
    spans
}

/// Issue #62 : date ISO « 2027-01-04 » → « 04/01 » pour les badges et
/// annotations compacts (tree ⇄ étendu, agenda « échéance »).
pub(crate) fn short_date(iso: &str) -> String {
    let b = iso.as_bytes();
    if b.len() == 10 && b[4] == b'-' && b[7] == b'-' {
        format!("{}/{}", &iso[8..10], &iso[5..7])
    } else if b.len() >= 16 && b[4] == b'-' && b[7] == b'-' && (b[10] == b'T' || b[10] == b't') {
        format!("{}/{} {}", &iso[8..10], &iso[5..7], &iso[11..])
    } else {
        iso.to_string()
    }
}

/// Compact time-of-day for an instant stamp; other stamps use `short_date`.
pub(crate) fn short_time(stamp: &str) -> String {
    let bytes = stamp.as_bytes();
    if bytes.len() >= 16 && (bytes[10] == b'T' || bytes[10] == b't') {
        stamp[11..].to_string()
    } else {
        short_date(stamp)
    }
}

pub(crate) fn draw_header(tui: &Tui, frame: &mut Frame, area: Rect) {
    // Issue #60 variante H2 : gauche = logo + nœud de vue ; centre = onglets de
    // mods (centrés) ; droite = filtre / armé / focus / tri / aide, filtrée à
    // la largeur disponible (fit_header_right).
    let active = tui.active_mod();
    let mut left = vec![Span::styled(
        format!("{} grit-rs ", theme::ICON_LOGO),
        Style::default()
            .fg(theme::BASE())
            .bg(theme::MAUVE())
            .add_modifier(Modifier::BOLD),
    )];
    let view_node = tui.graph.get(tui.view_id);
    left.push(Span::raw(" "));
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
    let mut tabs = Vec::new();
    for m in [Mod::Dashboard, Mod::Graph, Mod::Settings] {
        let on = m == active;
        tabs.push(Span::styled(
            format!(" {} ", m.name()),
            if on {
                Style::default()
                    .fg(theme::BASE())
                    .bg(theme::MAUVE())
                    .add_modifier(Modifier::BOLD)
            } else {
                theme::dim()
            },
        ));
    }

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
        format!(
            "{} ",
            t!(
                "tui-sort",
                "mode" => format!("{:?}", tui.sort_mode),
                "hidden" => if tui.hide_completed {
                    t!("tui-sort-hidden")
                } else {
                    String::new()
                }
            )
        ),
        theme::dim(),
    ));
    right_spans.push(Span::styled(t!("tui-hint-help-quit"), theme::dim()));

    let left_line = Line::from(left);
    let tabs_line = Line::from(tabs);
    // Largeur dispo pour la zone droite : terminal - gauche - onglets - 2
    // colonnes de respiration. Évite le débordement constaté à 100 cols.
    let fixed = left_line.width() + tabs_line.width() + 2;
    let avail = (area.width as usize).saturating_sub(fixed);
    let right_line = Line::from(fit_header_right(right_spans, avail));
    let h = Layout::horizontal([
        Constraint::Length(left_line.width() as u16),
        Constraint::Min(0),
        Constraint::Length(right_line.width() as u16),
    ])
    .split(area);
    frame.render_widget(Paragraph::new(left_line), h[0]);
    frame.render_widget(Paragraph::new(tabs_line).alignment(Alignment::Center), h[1]);
    frame.render_widget(Paragraph::new(right_line).alignment(Alignment::Right), h[2]);
}

pub(crate) fn icon_chip(icon: &str, accent: ratatui::style::Color) -> ratatui::text::Span<'static> {
    Span::styled(
        format!(" {icon} "),
        Style::default()
            .fg(theme::BASE())
            .bg(accent)
            .add_modifier(Modifier::BOLD),
    )
}

pub(crate) fn pane_block(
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
