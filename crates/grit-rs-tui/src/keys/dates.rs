//! Handler du sélecteur de dates (mode Dates).

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{Mode, Tui};

pub(crate) fn handle_dates(tui: &mut Tui, key: KeyEvent) -> bool {
    let (items, mut selected) = match &tui.mode {
        Mode::Dates { items, selected } => (items.clone(), *selected),
        _ => unreachable!(),
    };
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => tui.mode = Mode::Normal,
        KeyCode::Char('j') | KeyCode::Down => {
            if selected + 1 < items.len() {
                selected += 1;
            }
            tui.mode = Mode::Dates { items, selected };
        }
        KeyCode::Char('k') | KeyCode::Up => {
            selected = selected.saturating_sub(1);
            tui.mode = Mode::Dates { items, selected };
        }
        KeyCode::Enter => {
            if let Some(d) = items.get(selected) {
                let d = d.clone();
                tui.mode = Mode::Normal;
                if tui.armed.is_some() {
                    tui.perform_armed_on_date(&d);
                } else {
                    tui.set_view(&d);
                }
            }
        }
        _ => tui.mode = Mode::Dates { items, selected },
    }
    false
}
