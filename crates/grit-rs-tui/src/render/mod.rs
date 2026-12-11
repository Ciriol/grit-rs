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

use chrono::{Datelike, Duration, NaiveDate};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

use crate::state::{AgendaItem, Focus, Mode, PalCmd, Tui};
use crate::theme;
use grit_rs_core::model::{DAY_START_OFFSET_HOURS, Status, today};
use grit_rs_core::store::DateStat;
use grit_rs_core::t;
use grit_rs_core::text;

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
        Mode::Input(st) => overlays::draw_input(tui, frame, st.prompt.clone(), &st.buf),
        Mode::Confirm(st) => overlays::draw_confirm(frame, &st.prompt),
        Mode::Help => help::draw_help(frame, area),
        Mode::Settings { .. } => settings::draw_settings(tui, frame, area),
        Mode::Dates { items, selected } => overlays::draw_dates(frame, area, items, *selected),
        Mode::Palette { query, selected } => overlays::draw_palette(frame, area, query, *selected),
        Mode::Normal | Mode::Graph { .. } => {}
    }
}

pub(crate) fn draw_header(tui: &Tui, frame: &mut Frame, area: Rect) {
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
