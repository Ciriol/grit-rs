//! Handler du mode Settings (liste des réglages).

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{Mode, Tui};

pub(crate) fn handle_settings(tui: &mut Tui, key: KeyEvent) -> bool {
    let mut sel = match &tui.mode {
        Mode::Settings { sel } => *sel,
        _ => unreachable!(),
    };
    let n = tui.settings_rows().len().max(1);
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('S') | KeyCode::Tab => {
            tui.mode = Mode::Normal;
        }
        KeyCode::Char('j') | KeyCode::Down => sel = (sel + 1).min(n - 1),
        KeyCode::Char('k') | KeyCode::Up => sel = sel.saturating_sub(1),
        KeyCode::Enter
        | KeyCode::Char(' ')
        | KeyCode::Left
        | KeyCode::Right
        | KeyCode::Char('h')
        | KeyCode::Char('l') => {
            let kind = tui.settings_rows().get(sel).map(|r| r.kind);
            if let Some(kind) = kind {
                tui.activate_setting(kind);
            }
        }
        _ => {}
    }
    if matches!(tui.mode, Mode::Settings { .. }) {
        tui.mode = Mode::Settings { sel };
    }
    false
}
