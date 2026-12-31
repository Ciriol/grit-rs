//! Handlers des overlays transitoires : saisie (Input), confirmation, aide.

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{Mode, Tui};

pub(crate) fn handle_input(tui: &mut Tui, key: KeyEvent) -> bool {
    // clone to appease the borrow checker when submitting
    let mut st = match &tui.mode {
        Mode::Input(s) => s.clone(),
        _ => unreachable!(),
    };
    match key.code {
        KeyCode::Esc => {
            tui.add_draft = None;
            tui.mode = Mode::Normal;
        }
        KeyCode::Enter => tui.do_input(&st),
        KeyCode::Backspace => {
            st.backspace();
            tui.mode = Mode::Input(st);
        }
        KeyCode::Delete => {
            st.delete();
            tui.mode = Mode::Input(st);
        }
        KeyCode::Left => {
            st.move_left();
            tui.mode = Mode::Input(st);
        }
        KeyCode::Right => {
            st.move_right();
            tui.mode = Mode::Input(st);
        }
        KeyCode::Home => {
            st.move_home();
            tui.mode = Mode::Input(st);
        }
        KeyCode::End => {
            st.move_end();
            tui.mode = Mode::Input(st);
        }
        KeyCode::Char(c) => {
            st.insert(c);
            tui.mode = Mode::Input(st);
        }
        _ => tui.mode = Mode::Input(st),
    }
    false
}

pub(crate) fn handle_confirm(tui: &mut Tui, key: KeyEvent) -> bool {
    let action = match &tui.mode {
        Mode::Confirm(s) => s.action,
        _ => unreachable!(),
    };
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            tui.mode = Mode::Normal;
            tui.do_confirm(action);
        }
        _ => tui.mode = Mode::Normal,
    }
    false
}

pub(crate) fn handle_help(tui: &mut Tui, _key: KeyEvent) -> bool {
    tui.mode = Mode::Normal;
    false
}
