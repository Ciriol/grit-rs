use crossterm::event::{KeyCode, KeyEvent};

use crate::state::Tui;

/// Keys when the agenda pane has focus.
pub(crate) fn handle_agenda_keys(tui: &mut Tui, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') | KeyCode::Left | KeyCode::Char('h') => {
            tui.cal_agenda_move(-1)
        }
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Right | KeyCode::Char('l') => {
            tui.cal_agenda_move(1)
        }
        KeyCode::Enter => tui.cal_agenda_open(),
        _ => {}
    }
    false
}
