//! Handler de la palette de commandes + exécution des commandes.

use crossterm::event::{KeyCode, KeyEvent};

use grit_rs_core::model::today;
use grit_rs_core::t;

use crate::state::{
    Armed, ConfirmAction, ConfirmState, Focus, InputAction, InputState, Mode, PalCmd, Tui,
};

pub(crate) fn handle_palette(tui: &mut Tui, key: KeyEvent) -> bool {
    let (mut query, mut selected) = match &tui.mode {
        Mode::Palette { query, selected } => (query.clone(), *selected),
        _ => unreachable!(),
    };
    match key.code {
        KeyCode::Esc => {
            tui.mode = Mode::Normal;
            false
        }
        KeyCode::Enter => {
            let cmd = PalCmd::all()
                .iter()
                .filter(|c| c.label().to_lowercase().contains(&query.to_lowercase()))
                .nth(selected)
                .copied();
            tui.mode = Mode::Normal;
            if let Some(cmd) = cmd {
                run_palette_cmd(tui, cmd)
            } else {
                false
            }
        }
        KeyCode::Backspace => {
            query.pop();
            tui.mode = Mode::Palette { query, selected: 0 };
            false
        }
        KeyCode::Char(c) => {
            query.push(c);
            tui.mode = Mode::Palette { query, selected: 0 };
            false
        }
        KeyCode::Down => {
            selected += 1;
            tui.mode = Mode::Palette { query, selected };
            false
        }
        KeyCode::Up => {
            selected = selected.saturating_sub(1);
            tui.mode = Mode::Palette { query, selected };
            false
        }
        _ => {
            tui.mode = Mode::Palette { query, selected };
            false
        }
    }
}

pub(crate) fn run_palette_cmd(tui: &mut Tui, cmd: PalCmd) -> bool {
    match cmd {
        PalCmd::AddChild => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-add-child"),
                String::new(),
                InputAction::AddChild,
            ))
        }
        PalCmd::AddRoot => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-add-root"),
                String::new(),
                InputAction::AddRoot,
            ))
        }
        PalCmd::Rename => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-rename"),
                tui.selected_id()
                    .and_then(|id| tui.graph.get(id))
                    .map(|n| n.name.clone())
                    .unwrap_or_default(),
                InputAction::Rename,
            ))
        }
        PalCmd::Alias => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-alias"),
                String::new(),
                InputAction::Alias,
            ))
        }
        PalCmd::Check => {
            if let Some(id) = tui.selected_id() {
                let sel = id.to_string();
                match tui.app.check(&sel) {
                    Ok(()) => {
                        tui.info(t!("tui-checked", "id" => id));
                        tui.reload();
                    }
                    Err(e) => tui.error(e.to_string()),
                }
            }
        }
        PalCmd::Uncheck => {
            if let Some(id) = tui.selected_id() {
                let sel = id.to_string();
                match tui.app.uncheck(&sel) {
                    Ok(()) => {
                        tui.info(t!("tui-unchecked", "id" => id));
                        tui.reload();
                    }
                    Err(e) => tui.error(e.to_string()),
                }
            }
        }
        PalCmd::Link => {
            if let Some(id) = tui.selected_id() {
                tui.arm(Armed::Link(id));
            }
        }
        PalCmd::Unlink => {
            if let Some(id) = tui.selected_id() {
                tui.arm(Armed::Unlink(id));
            }
        }
        PalCmd::Move => {
            if let Some(id) = tui.selected_id() {
                let origin = tui.graph.get(id).and_then(|n| n.parents.first().copied());
                tui.arm(Armed::Move { node: id, origin });
            }
        }
        PalCmd::HideCompleted => tui.toggle_hide_completed(),
        PalCmd::SortMode => tui.cycle_sort_mode(),
        PalCmd::GraphView => tui.enter_graph(),
        PalCmd::Calendar => tui.focus = Focus::Calendar,
        PalCmd::AgendaFocus => tui.focus = Focus::Agenda,
        PalCmd::Theme => tui.theme_cycle(),
        PalCmd::Delete => {
            if let Some(id) = tui.selected_id() {
                tui.mode = Mode::Confirm(ConfirmState {
                    prompt: t!("tui-confirm-delete", "id" => id),
                    action: ConfirmAction::Delete,
                });
            }
        }
        PalCmd::DeleteRecursive => {
            if let Some(id) = tui.selected_id() {
                tui.mode = Mode::Confirm(ConfirmState {
                    prompt: t!("tui-confirm-delete-recursive", "id" => id),
                    action: ConfirmAction::DeleteRecursive,
                });
            }
        }
        PalCmd::Import => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-import"),
                String::new(),
                InputAction::ImportFile,
            ))
        }
        PalCmd::ViewNode => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-view"),
                String::new(),
                InputAction::ViewNode,
            ))
        }
        PalCmd::Today => tui.set_view(&today()),
        PalCmd::Dates => {
            let items = tui.date_list();
            let selected = items.iter().position(|d| *d == tui.view).unwrap_or(0);
            tui.mode = Mode::Dates { items, selected };
        }
        PalCmd::Stat => tui.show_stat = !tui.show_stat,
        PalCmd::Filter => {
            tui.mode = Mode::Input(InputState::new(
                t!("tui-prompt-filter"),
                tui.filter.clone().unwrap_or_default(),
                InputAction::Filter,
            ))
        }
        PalCmd::Reload => {
            tui.reload();
            tui.info(t!("tui-reloaded"));
        }
        PalCmd::Help => tui.mode = Mode::Help,
        PalCmd::Settings => {
            tui.last_mod = crate::state::Mod::Settings;
            tui.mode = Mode::Settings { sel: 0 };
        }
        PalCmd::Quit => return true,
    }
    false
}
