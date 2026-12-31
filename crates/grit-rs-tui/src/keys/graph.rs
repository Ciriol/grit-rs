//! Handler du mode graphe (navigation, actions armées, toggles).

use crossterm::event::{KeyCode, KeyEvent};

use grit_rs_core::model::GritGraphExt;
use grit_rs_core::t;

use crate::state::{Armed, Mode, Tui};

pub(crate) fn handle_graph(tui: &mut Tui, key: KeyEvent) -> bool {
    let (mut sel, mut sx, mut sy) = match &tui.mode {
        Mode::Graph {
            sel,
            scroll_x,
            scroll_y,
        } => (*sel, *scroll_x, *scroll_y),
        _ => unreachable!(),
    };
    let n_boxes = tui
        .graph_layout
        .as_ref()
        .map(|l| l.boxes.len())
        .unwrap_or(0);
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('w') => {
            tui.mode = Mode::Normal;
        }
        KeyCode::Tab => {
            // cycle vers le mod Settings
            tui.last_mod = crate::state::Mod::Settings;
            tui.mode = Mode::Settings { sel: 0 };
        }
        KeyCode::Char('j') | KeyCode::Down => {
            if n_boxes > 0 {
                sel = (sel + 1).min(n_boxes - 1);
            }
        }
        KeyCode::Char('k') | KeyCode::Up => sel = sel.saturating_sub(1),
        KeyCode::Left | KeyCode::Char('h') => sx = sx.saturating_sub(4),
        KeyCode::Right | KeyCode::Char('l') => sx = sx.saturating_add(4),
        KeyCode::PageUp => sy = sy.saturating_sub(4),
        KeyCode::PageDown => sy = sy.saturating_add(4),
        KeyCode::Enter => {
            let id = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id));
            if tui.armed.is_some() {
                // action armée (L/u/m) : la cible est le nœud sélectionné
                if let Some(id) = id {
                    tui.perform_armed_on_target(&id.to_string());
                    tui.refresh_graph();
                    sel = sel.min(n_boxes.saturating_sub(1));
                }
            } else {
                tui.mode = Mode::Normal;
                if let Some(id) = id {
                    tui.set_view(&id.to_string());
                }
            }
        }
        KeyCode::Char('L') => {
            if let Some(id) = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id))
            {
                tui.arm(Armed::Link(id));
            }
        }
        KeyCode::Char('u') => {
            if let Some(id) = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id))
            {
                tui.arm(Armed::Unlink(id));
            }
        }
        KeyCode::Char('m') => {
            if let Some(id) = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id))
            {
                let origin = tui.graph.parents(id).first().copied();
                tui.arm(Armed::Move { node: id, origin });
            }
        }
        KeyCode::Char('c') => {
            // replier / déplier le sous-arbre du nœud sélectionné
            if let Some(id) = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id))
            {
                if !tui.graph_collapsed.remove(&id) {
                    tui.graph_collapsed.insert(id);
                }
                tui.refresh_graph();
                let n = tui
                    .graph_layout
                    .as_ref()
                    .map(|l| l.boxes.len())
                    .unwrap_or(1)
                    .max(1);
                sel = sel.min(n - 1);
            }
        }
        KeyCode::Char('f') => {
            tui.graph_filter_open = !tui.graph_filter_open;
            tui.refresh_graph();
            let n = tui
                .graph_layout
                .as_ref()
                .map(|l| l.boxes.len())
                .unwrap_or(1)
                .max(1);
            sel = sel.min(n - 1);
        }
        KeyCode::Char('a') => {
            // Toggle whole-database view vs current root's sub-DAG.
            tui.graph_show_all = !tui.graph_show_all;
            tui.refresh_graph();
            let n = tui
                .graph_layout
                .as_ref()
                .map(|l| l.boxes.len())
                .unwrap_or(1)
                .max(1);
            sel = sel.min(n - 1);
            sx = 0;
            sy = 0;
            if tui.graph_show_all {
                tui.info(t!("tui-graph-show-all-on"));
            } else {
                tui.info(t!("tui-graph-show-all-off", "root" => tui.graph_root));
            }
        }
        KeyCode::Char('i') => {
            // Toggle ID-only labels vs full names.
            tui.graph_ids_only = !tui.graph_ids_only;
            tui.refresh_graph();
            let n = tui
                .graph_layout
                .as_ref()
                .map(|l| l.boxes.len())
                .unwrap_or(1)
                .max(1);
            sel = sel.min(n - 1);
            if tui.graph_ids_only {
                tui.info(t!("tui-graph-ids-only-on"));
            } else {
                tui.info(t!("tui-graph-ids-only-off"));
            }
        }
        KeyCode::Char(' ') | KeyCode::Char('x') => {
            let id = tui
                .graph_layout
                .as_ref()
                .and_then(|l| l.boxes.get(sel).map(|b| b.id));
            if let Some(id) = id {
                let st = tui.graph.status(id);
                let r = if st == grit_rs_core::model::Status::Completed {
                    tui.app.uncheck(&id.to_string())
                } else {
                    tui.app.check(&id.to_string())
                };
                match r {
                    Ok(()) => {
                        tui.reload();
                        tui.refresh_graph();
                        sel = sel.min(n_boxes.saturating_sub(1));
                    }
                    Err(e) => tui.error(e.to_string()),
                }
            }
        }
        _ => {}
    }
    if matches!(tui.mode, Mode::Graph { .. }) {
        tui.mode = Mode::Graph {
            sel,
            scroll_x: sx,
            scroll_y: sy,
        };
    }
    false
}
