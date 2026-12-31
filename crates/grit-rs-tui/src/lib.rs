//! Interactive TUI (ratatui + crossterm).

pub mod plugin;
pub mod render;
pub mod state;
pub mod theme;

use std::io;
use std::time::Duration;

use crossterm::event::{
    EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton,
    MouseEventKind, poll, read,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use grit_rs_core::app::App;
use grit_rs_core::config::BackendConfig;
use grit_rs_core::model::today;
use grit_rs_core::plugin::PluginError;
use grit_rs_core::t;
use state::{
    Armed, ConfirmAction, ConfirmState, Focus, InputAction, InputState, Mode, PalCmd, Tui,
};

/// Run the plugin.
pub fn run(cfg: &BackendConfig, lang_override: Option<&str>) -> Result<(), PluginError> {
    let app = App::open_backend(cfg)?;
    // Langue : --lang / GRIT_LANG (explicite) > meta `lang` > env (déjà fait
    // dans main). La meta n'est appliquée que sans override explicite.
    if lang_override.is_none()
        && let Some(l) = app.meta_get("lang").ok().flatten()
    {
        grit_rs_core::i18n::init(Some(&l));
    }
    let mut tui = Tui::new(app, today());
    tui.lang_explicit = lang_override.map(str::to_string);
    tui.info(t!("tui-welcome"));

    ratatui::init();
    crossterm::execute!(io::stdout(), EnableMouseCapture)?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let res = event_loop(&mut tui, &mut terminal);
    crossterm::execute!(io::stdout(), crossterm::event::DisableMouseCapture).ok();
    ratatui::restore();
    res
}

/// Render a demo dashboard frame as ANSI truecolor text — used by the hidden
/// `grit-rs dump-frame` command (docs/screenshots regeneration).
pub fn dump_frame_ansi() -> String {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    theme::init(std::env::var("GRIT_THEME").ok().as_deref(), None);
    let db = std::env::temp_dir().join(format!("grit-rs-dump-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db);
    let app = App::open(&db).expect("demo db");
    let today = today();
    let (trash, _) = app
        .add_child("Take out the trash", &today)
        .expect("demo db accepts adds");
    app.check(&trash.to_string()).expect("demo check");
    app.add_child("Do the laundry", &today).expect("demo add");
    let (g, _) = app.add_child("Get groceries", &today).expect("demo add");
    app.add_child("Bread", &g.to_string()).expect("demo add");
    app.add_child("Milk", &g.to_string()).expect("demo add");
    let mut tui = Tui::new(app, today.clone());
    tui.cal_cursor = Tui::parse_view_date(&today);
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let c = &buf[(x, y)];
            out.push_str("\x1b[0m");
            if let ratatui::style::Color::Rgb(r, g, b) = c.fg {
                out.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
            }
            if let ratatui::style::Color::Rgb(r, g, b) = c.bg {
                out.push_str(&format!("\x1b[48;2;{r};{g};{b}m"));
            }
            if c.modifier.contains(ratatui::style::Modifier::BOLD) {
                out.push_str("\x1b[1m");
            }
            out.push_str(c.symbol());
        }
        out.push_str("\x1b[0m\n");
    }
    let _ = std::fs::remove_file(&db);
    out
}

fn event_loop(
    tui: &mut Tui,
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), PluginError> {
    let mut last_mouse: Option<(u16, u16)> = None;
    loop {
        terminal.draw(|f| render::draw(tui, f))?;
        if !poll(Duration::from_millis(500))? {
            continue;
        }
        match read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                if handle_key(tui, key) {
                    break;
                }
            }
            Event::Mouse(me) => {
                match me.kind {
                    MouseEventKind::Down(MouseButton::Left) => {
                        tui.handle_click(me.column, me.row);
                    }
                    MouseEventKind::Drag(MouseButton::Left) => {
                        if let Some((px, py)) = last_mouse {
                            tui.handle_drag(me.column, me.row, px, py);
                        }
                    }
                    _ => {}
                }
                last_mouse = Some((me.column, me.row));
            }
            Event::Resize(..) => {}
            _ => {}
        }
    }
    Ok(())
}

/// Returns true when the user asked to quit.
fn handle_key(tui: &mut Tui, key: KeyEvent) -> bool {
    match &mut tui.mode {
        Mode::Input(_) => {
            // clone to appease the borrow checker when submitting
            let mut st = match &tui.mode {
                Mode::Input(s) => s.clone(),
                _ => unreachable!(),
            };
            match key.code {
                KeyCode::Esc => tui.mode = Mode::Normal,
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
        Mode::Confirm(_) => {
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
        Mode::Help => {
            tui.mode = Mode::Normal;
            false
        }
        Mode::Settings { .. } => {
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
        Mode::Dates { .. } => {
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
        Mode::Palette { .. } => {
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
        Mode::Graph { .. } => {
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
                        let origin = tui.graph.get(id).and_then(|n| n.parents.first().copied());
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
        Mode::Normal => handle_normal(tui, key),
    }
}

fn run_palette_cmd(tui: &mut Tui, cmd: PalCmd) -> bool {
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

fn handle_normal(tui: &mut Tui, key: KeyEvent) -> bool {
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
                Focus::Tree => handle_tree_keys(tui, key, ctrl),
                Focus::Calendar => handle_cal_keys(tui, key),
                Focus::Agenda => handle_agenda_keys(tui, key),
            };
        }
    }
    false
}

/// Keys when the tree pane has focus (the classic grit-rs bindings).
fn handle_tree_keys(tui: &mut Tui, key: KeyEvent, ctrl: bool) -> bool {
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

/// Keys when the calendar pane has focus.
fn handle_cal_keys(tui: &mut Tui, key: KeyEvent) -> bool {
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

/// Keys when the agenda pane has focus.
fn handle_agenda_keys(tui: &mut Tui, key: KeyEvent) -> bool {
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
