//! Handler du mode Normal : touches globales puis dispatch par focus.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use grit_rs_core::t;

use crate::state::{Focus, InputAction, InputState, Mode, Tui};

use super::{agenda, calendar, tree};

pub(crate) fn handle_normal(tui: &mut Tui, key: KeyEvent) -> bool {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    // Global keys, whatever the focused pane.
    match key.code {
        KeyCode::Char('q') => return true,
        KeyCode::Char('?') => tui.mode = Mode::Help,
        KeyCode::Char('p') => tui.theme_cycle(),
        KeyCode::Char(':') => {
            tui.mode = Mode::Palette {
                query: String::new(),
                selected: 0,
            }
        }
        KeyCode::Char('/') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-filter-short"),
                tui.filter.clone().unwrap_or_default(),
                InputAction::Filter,
            ))
        }
        KeyCode::Tab => tui.cycle_mod(),
        KeyCode::BackTab => tui.focus_next(),
        KeyCode::Char('g') => tui.enter_graph(),
        KeyCode::Char('S') => {
            tui.last_mod = crate::state::Mod::Settings;
            tui.mode = Mode::Settings { sel: 0 };
        }
        KeyCode::Char('c') => tui.focus = Focus::Calendar,
        KeyCode::Esc => {
            tui.focus = Focus::Tree;
            tui.armed = None;
            tui.filter = None;
            tui.rebuild_rows();
            tui.message = None;
        }
        KeyCode::Char('R') => {
            tui.reload();
            tui.info(t!("tui-reloaded-db"));
        }
        _ => {
            return match tui.focus {
                Focus::Tree => tree::handle_tree_keys(tui, key, ctrl),
                Focus::Calendar => calendar::handle_cal_keys(tui, key),
                Focus::Agenda => agenda::handle_agenda_keys(tui, key),
            };
        }
    }
    false
}
