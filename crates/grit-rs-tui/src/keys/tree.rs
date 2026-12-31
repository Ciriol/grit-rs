use crossterm::event::{KeyCode, KeyEvent};

use grit_rs_core::model::today;
use grit_rs_core::t;

use crate::state::{Armed, ConfirmAction, ConfirmState, InputAction, InputState, Mode, Tui};

/// Keys when the tree pane has focus (the classic grit-rs bindings).
pub(crate) fn handle_tree_keys(tui: &mut Tui, key: KeyEvent, ctrl: bool) -> bool {
    match key.code {
        KeyCode::Char('j') | KeyCode::Down => tui.move_sel(1),
        KeyCode::Char('k') | KeyCode::Up => tui.move_sel(-1),
        KeyCode::Home => tui.selected = 0,
        KeyCode::Char('G') | KeyCode::End => {
            if !tui.rows.is_empty() {
                tui.selected = tui.rows.len() - 1;
            }
        }
        KeyCode::PageDown => tui.move_sel(10),
        KeyCode::PageUp => tui.move_sel(-10),
        KeyCode::Char('d') if ctrl => tui.move_sel(10),
        KeyCode::Char('u') if ctrl => tui.move_sel(-10),
        KeyCode::Char('h') | KeyCode::Left => tui.collapse(),
        KeyCode::Char('l') | KeyCode::Right => tui.toggle_expand(),
        KeyCode::Enter => {
            if tui.armed.is_some() {
                tui.perform_armed();
            } else {
                tui.toggle_expand();
            }
        }
        KeyCode::Char(' ') | KeyCode::Char('x') => tui.toggle_check(),
        KeyCode::Char('a') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-add-child"),
                String::new(),
                InputAction::AddChild,
            ))
        }
        KeyCode::Char('A') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-add-root"),
                String::new(),
                InputAction::AddRoot,
            ))
        }
        KeyCode::Char('r') => {
            let cur = tui
                .selected_id()
                .and_then(|id| tui.graph.get(id))
                .map(|n| n.name.clone())
                .unwrap_or_default();
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-rename"),
                cur,
                InputAction::Rename,
            ))
        }
        KeyCode::Char('e') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-alias"),
                tui.selected_id()
                    .and_then(|id| tui.graph.get(id))
                    .and_then(|n| n.alias.clone())
                    .unwrap_or_default(),
                InputAction::Alias,
            ))
        }
        KeyCode::Char('L') => {
            if let Some(id) = tui.selected_id() {
                tui.arm(Armed::Link(id));
            }
        }
        KeyCode::Char('m') => {
            if let Some(id) = tui.selected_id() {
                let origin = tui.graph.get(id).and_then(|n| n.parents.first().copied());
                tui.arm(Armed::Move { node: id, origin });
            }
        }
        KeyCode::Char('C') => tui.toggle_hide_completed(),
        KeyCode::Char('O') => tui.cycle_sort_mode(),
        KeyCode::Char('w') => tui.enter_graph(),
        KeyCode::Char('u') => {
            if let Some(id) = tui.selected_id() {
                tui.arm(Armed::Unlink(id));
            }
        }
        KeyCode::Char('d') => {
            if let Some(id) = tui.selected_id() {
                tui.mode = Mode::Confirm(ConfirmState {
                    prompt: t!("tui-confirm-delete", "id" => id),
                    action: ConfirmAction::Delete,
                });
            }
        }
        KeyCode::Char('D') => {
            if let Some(id) = tui.selected_id() {
                tui.mode = Mode::Confirm(ConfirmState {
                    prompt: t!("tui-confirm-delete-recursive", "id" => id),
                    action: ConfirmAction::DeleteRecursive,
                });
            }
        }
        KeyCode::Char('i') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-import"),
                String::new(),
                InputAction::ImportFile,
            ))
        }
        KeyCode::Char('v') => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-view"),
                String::new(),
                InputAction::ViewNode,
            ))
        }
        KeyCode::Char('s') => tui.show_stat = !tui.show_stat,
        KeyCode::Char('t') => {
            let items = tui.date_list();
            let selected = items.iter().position(|d| *d == tui.view).unwrap_or(0);
            tui.mode = Mode::Dates { items, selected };
        }
        KeyCode::Char('T') => tui.set_view(&today()),
        KeyCode::Char(',') => tui.step_date(false),
        KeyCode::Char('.') => tui.step_date(true),
        _ => {}
    }
    false
}
