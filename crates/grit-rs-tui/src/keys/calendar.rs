use crossterm::event::{KeyCode, KeyEvent};

use crate::state::Tui;

/// Keys when the calendar pane has focus.
pub(crate) fn handle_cal_keys(tui: &mut Tui, key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Left | KeyCode::Char('h') => tui.cal_move_days(-1),
        KeyCode::Right | KeyCode::Char('l') => tui.cal_move_days(1),
        KeyCode::Up | KeyCode::Char('k') => tui.cal_move_days(-7),
        KeyCode::Down | KeyCode::Char('j') => tui.cal_move_days(7),
        KeyCode::Char('[') | KeyCode::PageUp => tui.cal_step_month(-1),
        KeyCode::Char(']') | KeyCode::PageDown => tui.cal_step_month(1),
        KeyCode::Char('t') => tui.cal_today(),
        KeyCode::Char('W') => tui.cal_toggle_week_start(),
        KeyCode::Enter => tui.cal_open_day(),
        KeyCode::Char('a') => tui.cal_add(),
        _ => {}
    }
    false
}
