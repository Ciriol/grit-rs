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
mod tests {
    use super::*;
    use grit_rs_core::app::App;
    use grit_rs_core::plugin::PluginError;
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use state::InputAction;

    fn tui_with_data() -> Tui {
        let app = App::open_in_memory().unwrap();
        app.add_child("Take out the trash", "2020-11-10").unwrap();
        app.add_child("Do the laundry", "2020-11-10").unwrap();
        let (g, _) = app.add_child("Get groceries", "2020-11-10").unwrap();
        app.add_child("Bread", &g.to_string()).expect("demo add");
        app.add_child("Milk", &g.to_string()).expect("demo add");
        Tui::new(app, "2020-11-10".to_string())
    }

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    fn type_text(tui: &mut Tui, text: &str) {
        for c in text.chars() {
            handle_key(tui, key(c));
        }
    }

    #[test]
    fn navigation_and_expand() {
        let mut tui = tui_with_data();
        // rows: date(0), groceries, Bread, Milk, laundry, trash (name-sorted)
        assert!(tui.rows.len() >= 4);
        assert_eq!(tui.selected, 0);
        handle_key(&mut tui, key('j'));
        assert_eq!(tui.selected, 1);
        handle_key(&mut tui, key('k'));
        assert_eq!(tui.selected, 0);
        handle_key(&mut tui, key('G'));
        assert_eq!(tui.selected, tui.rows.len() - 1);
        handle_key(&mut tui, KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
        assert_eq!(tui.selected, 0);
        // collapse the groceries node (find its row by name)
        let pos = tui
            .rows
            .iter()
            .position(|r| {
                tui.graph
                    .get(r.id)
                    .map(|n| n.name == "Get groceries")
                    .unwrap_or(false)
            })
            .unwrap();
        tui.selected = pos;
        let id = tui.rows[pos].id;
        handle_key(&mut tui, key('l')); // expand/collapse toggle
        assert!(tui.collapsed.contains(&id));
        let n = tui.rows.len();
        handle_key(&mut tui, key('l'));
        assert!(!tui.collapsed.contains(&id));
        assert!(tui.rows.len() > n);
    }

    #[test]
    fn mod_tabs_in_header_and_tab_cycle() {
        fn header_line(tui: &mut Tui) -> String {
            let backend = TestBackend::new(100, 30);
            let mut terminal = ratatui::Terminal::new(backend).unwrap();
            terminal.draw(|f| render::draw(tui, f)).unwrap();
            let buf = terminal.backend().buffer();
            let mut s = String::new();
            for x in 0..buf.area.width {
                s.push_str(buf[(x, 0)].symbol());
            }
            s
        }
        let mut tui = tui_with_data(); // vue = 2020-11-10
        // header H2 (issue #60) : logo + date de la vue à gauche, onglets centrés
        let header = header_line(&mut tui);
        let names = [
            state::Mod::Dashboard.name(),
            state::Mod::Graph.name(),
            state::Mod::Settings.name(),
        ];
        for tab in &names {
            assert!(header.contains(tab), "header:\n{header}");
        }
        let pos_date = header.find("2020-11-10").unwrap();
        let pos_tabs = header.find(&names[0]).unwrap();
        assert!(
            pos_date < pos_tabs,
            "date avant les onglets (H2):\n{header}"
        );
        assert_eq!(tui.active_mod(), state::Mod::Dashboard);
        // Tab cycle : dashboard -> graph -> settings -> dashboard
        handle_key(&mut tui, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        assert_eq!(tui.active_mod(), state::Mod::Graph);
        handle_key(&mut tui, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Settings { .. }));
        assert_eq!(tui.active_mod(), state::Mod::Settings);
        // en mod settings, le header reste visible (overlay sur main seulement)
        let header = header_line(&mut tui);
        assert!(
            header.contains(&state::Mod::Settings.name()) && header.contains("2020-11-10"),
            "header visible en mod settings:\n{header}"
        );
        handle_key(&mut tui, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // g ouvre le mod graph, Esc retourne au dashboard
        handle_key(&mut tui, key('g'));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // S ouvre settings, Esc retourne au dashboard
        handle_key(&mut tui, key('S'));
        assert!(matches!(tui.mode, Mode::Settings { .. }));
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // BackTab cycle encore le focus des panneaux (tree -> calendar -> agenda)
        handle_key(
            &mut tui,
            KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
        );
        assert_eq!(tui.focus, Focus::Calendar);
    }

    #[test]
    fn add_child_via_input() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('a'));
        assert!(matches!(&tui.mode, Mode::Input(st) if st.action == InputAction::AddChild));
        type_text(&mut tui, "Call Dad");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // node exists now
        let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        assert!(g.nodes().values().any(|n| n.name == "Call Dad"));
        assert!(tui.rows.iter().any(|r| {
            tui.graph
                .get(r.id)
                .map(|n| n.name == "Call Dad")
                .unwrap_or(false)
        }));
    }

    #[test]
    fn check_toggle_and_status() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('j')); // select first child
        let id = tui.selected_id().unwrap();
        handle_key(&mut tui, key(' '));
        let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        assert_eq!(g.status(id), grit_rs_core::model::Status::Completed);
        // date node now in progress
        let date_id = g.root_ids()[0];
        assert_eq!(g.status(date_id), grit_rs_core::model::Status::InProgress);
        handle_key(&mut tui, key(' ')); // toggle back
        let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        assert_eq!(g.status(id), grit_rs_core::model::Status::Inactive);
    }

    #[test]
    fn rename_and_alias() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('j'));
        let id = tui.selected_id().unwrap();
        handle_key(&mut tui, key('r'));
        type_text(&mut tui, "X");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // name starts with old name + X? we prefilled the buffer with current name
        let g = tui.app.get_graph(&id.to_string()).unwrap().unwrap();
        assert!(g.get(id).unwrap().name.ends_with('X'));
        handle_key(&mut tui, key('e'));
        type_text(&mut tui, "ali");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(
            tui.app.resolve("ali").unwrap(),
            grit_rs_core::app::Resolved::Id(id)
        );
    }

    #[test]
    fn input_cursor_editing() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('j'));
        let id = tui.selected_id().unwrap();
        let original = tui.graph.get(id).unwrap().name.clone();
        let chars: Vec<char> = original.chars().collect();
        let n = chars.len();
        assert!(n >= 4, "test needs a name of at least 4 chars");

        // open rename: buffer prefilled, cursor at the end
        handle_key(&mut tui, key('r'));
        let Mode::Input(st) = &tui.mode else {
            panic!("expected input mode");
        };
        assert_eq!(st.buf, original);
        assert_eq!(st.cursor, n);

        // move 3 chars left and insert in the middle — no clearing needed
        for _ in 0..3 {
            handle_key(&mut tui, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        }
        type_text(&mut tui, "X");
        // buf = chars[..n-3] + "X" + chars[n-3..], cursor after X
        handle_key(
            &mut tui,
            KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
        );
        // backspace removed the X: buf = original again, cursor at n-3
        handle_key(&mut tui, KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));
        // delete removed the char under the cursor: buf = chars[..n-3] + chars[n-2..]
        type_text(&mut tui, "Y");
        // buf = chars[..n-3] + "Y" + chars[n-2..]
        // Home / End jump to the bounds
        handle_key(&mut tui, KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
        type_text(&mut tui, ">");
        handle_key(&mut tui, KeyEvent::new(KeyCode::End, KeyModifiers::NONE));
        type_text(&mut tui, "<");

        let mut expected = String::from(">");
        expected.extend(chars[..n - 3].iter());
        expected.push('Y');
        expected.extend(chars[n - 2..].iter());
        expected.push('<');
        let Mode::Input(st) = &tui.mode else {
            panic!("expected input mode");
        };
        assert_eq!(st.buf, expected);
        assert_eq!(st.cursor, expected.chars().count());

        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let g = tui.app.get_graph(&id.to_string()).unwrap().unwrap();
        assert_eq!(g.get(id).unwrap().name, expected);
    }

    #[test]
    fn link_armed_and_performed() {
        let mut tui = tui_with_data();
        let root = tui.app.add_root("projet").unwrap();
        // select a task under the date, arm link from it is odd; arm from root instead
        tui.set_view(&root.to_string());
        let target = {
            let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
            *g.all_ids()
                .iter()
                .find(|&&i| {
                    tui.app
                        .store
                        .get_node(i)
                        .unwrap()
                        .map(|n| n.name == "Bread")
                        .unwrap_or(false)
                })
                .unwrap()
        };
        handle_key(&mut tui, key('L'));
        assert!(matches!(tui.armed, Some(Armed::Link(id)) if id == root));
        tui.set_view("2020-11-10");
        // move to Bread row
        let pos = tui.rows.iter().position(|r| r.id == target).unwrap();
        tui.selected = pos;
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        let g = tui.app.get_graph(&root.to_string()).unwrap().unwrap();
        assert!(g.get(target).unwrap().parents.contains(&root));
    }

    #[test]
    fn armed_link_unlink_move_target_calendar_date() {
        use grit_rs_core::date::{self, Date};
        let mut tui = tui_with_data(); // view = 2020-11-10
        tui.app.add_child("later", "2020-11-12").unwrap();
        let milk = tui
            .app
            .all_nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name == "Milk")
            .unwrap()
            .id;
        let pos = tui.rows.iter().position(|r| r.id == milk).unwrap();
        tui.selected = pos;
        // arm a link on Milk, then Enter on a calendar date: Milk becomes a
        // child of that date (the only valid direction towards a date node)
        handle_key(&mut tui, key('L'));
        assert!(matches!(tui.armed, Some(Armed::Link(id)) if id == milk));
        handle_key(&mut tui, key('c'));
        assert_eq!(tui.focus, Focus::Calendar);
        tui.cal_cursor = date::ymd_i32(2020, 11, 12).unwrap();
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        assert_eq!(tui.focus, Focus::Calendar); // focus stays on the calendar
        assert_eq!(tui.view, "2020-11-10"); // view unchanged
        let g = tui.app.get_graph("2020-11-12").unwrap().unwrap();
        // the graph contains both date nodes (cross-link pulls the other one
        // in), so find the date node by name rather than root_ids()[0]
        let date2 = *g
            .nodes()
            .iter()
            .find(|(_, n)| n.name == "2020-11-12")
            .unwrap()
            .0;
        assert!(g.get(milk).unwrap().parents.contains(&date2));
        // arm an unlink on Milk, Enter on the same calendar date: link removed
        tui.focus = Focus::Tree;
        tui.selected = pos;
        handle_key(&mut tui, key('u'));
        assert!(matches!(tui.armed, Some(Armed::Unlink(id)) if id == milk));
        handle_key(&mut tui, key('c')); // back to the calendar pane (cursor still 2020-11-12)
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        // milk is no longer reachable from 2020-11-12; check its parents via 2020-11-10
        assert!(
            tui.app
                .get_graph("2020-11-12")
                .unwrap()
                .unwrap()
                .get(milk)
                .is_none()
        );
        let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        assert!(!g.get(milk).unwrap().parents.contains(&date2));
        // arm a move of "Do the laundry" (parent = 2020-11-10), Enter on
        // 2020-11-12 in the calendar: node moved under that date
        let lpos = tui
            .rows
            .iter()
            .position(|r| {
                tui.graph
                    .get(r.id)
                    .map(|n| n.name == "Do the laundry")
                    .unwrap_or(false)
            })
            .unwrap();
        let lid = tui.rows[lpos].id;
        tui.focus = Focus::Tree;
        tui.selected = lpos;
        handle_key(&mut tui, key('m'));
        let g1 = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        let date1 = *g1
            .nodes()
            .iter()
            .find(|(_, n)| n.name == "2020-11-10")
            .unwrap()
            .0;
        assert!(
            matches!(tui.armed, Some(Armed::Move { node, origin }) if node == lid && origin == Some(date1))
        );
        handle_key(&mut tui, key('c'));
        tui.cal_cursor = date::ymd_i32(2020, 11, 12).unwrap();
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        let g = tui.app.get_graph("2020-11-12").unwrap().unwrap();
        assert_eq!(g.get(lid).unwrap().parents, vec![date2]);
    }

    #[test]
    fn armed_link_on_future_date_cell_by_click_and_in_dates_picker() {
        use grit_rs_core::date::{self, Date};
        use ratatui::layout::Rect;
        let mut tui = tui_with_data();
        tui.app.add_child("later", "2020-11-12").unwrap();
        let milk = tui
            .app
            .all_nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name == "Milk")
            .unwrap()
            .id;
        let pos = tui.rows.iter().position(|r| r.id == milk).unwrap();
        tui.selected = pos;
        handle_key(&mut tui, key('L'));
        // click on a future date cell: the date node is created and Milk linked under it
        let future = date::ymd_i32(2030, 1, 15).unwrap();
        tui.cal_cells = vec![(Rect::new(3, 4, 6, 3), future)];
        tui.handle_click(4, 5);
        assert!(tui.armed.is_none());
        let g = tui.app.get_graph("2030-01-15").unwrap().unwrap();
        let d = *g
            .nodes()
            .iter()
            .find(|(_, n)| n.name == "2030-01-15")
            .unwrap()
            .0;
        assert!(g.get(milk).unwrap().parents.contains(&d));
        // same through the dates picker overlay (t then Enter on 2020-11-12)
        tui.app.unlink("2030-01-15", &milk.to_string()).unwrap();
        handle_key(&mut tui, key('L'));
        assert!(matches!(tui.armed, Some(Armed::Link(_))));
        handle_key(&mut tui, key('t')); // dates picker, selected = current view
        match &tui.mode {
            Mode::Dates { items, selected } => {
                assert!(items.contains(&"2020-11-12".to_string()));
                let target = items.iter().position(|d| d == "2020-11-12").unwrap();
                let sel = *selected;
                for _ in 0..target.abs_diff(sel) {
                    handle_key(&mut tui, key(if target > sel { 'j' } else { 'k' }));
                }
            }
            other => panic!("expected Dates, got {other:?}"),
        }
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        assert!(matches!(tui.mode, Mode::Normal));
        let g = tui.app.get_graph("2020-11-12").unwrap().unwrap();
        let date2 = *g
            .nodes()
            .iter()
            .find(|(_, n)| n.name == "2020-11-12")
            .unwrap()
            .0;
        assert!(g.get(milk).unwrap().parents.contains(&date2));
    }

    #[test]
    fn delete_with_confirm() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('j'));
        let id = tui.selected_id().unwrap();
        handle_key(&mut tui, key('d'));
        assert!(matches!(tui.mode, Mode::Confirm(_)));
        handle_key(&mut tui, key('y'));
        assert!(tui.app.store.get_node(id).unwrap().is_none());
    }

    #[test]
    fn dates_picker_and_step() {
        let mut tui = tui_with_data();
        tui.app.add_child("later", "2020-11-12").unwrap();
        handle_key(&mut tui, key('t'));
        match &tui.mode {
            Mode::Dates { items, .. } => {
                assert!(items.contains(&"2020-11-12".to_string()));
                assert!(items.contains(&"2020-11-10".to_string()));
            }
            other => panic!("expected Dates, got {other:?}"),
        }
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // step to next date
        tui.step_date(true);
        assert_eq!(tui.view, "2020-11-12");
        tui.step_date(false);
        assert_eq!(tui.view, "2020-11-10");
    }

    #[test]
    fn date_list_stays_unique_with_cross_linked_task() {
        // A task with two parents (one under each date) makes the
        // bidirectional BFS of one date's graph contain the other date node;
        // the picker must still list each date exactly once.
        let tui = tui_with_data();
        tui.app.add_child("later", "2020-11-12").unwrap();
        let milk = tui
            .app
            .all_nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name == "Milk")
            .unwrap()
            .id;
        tui.app.link("2020-11-12", &milk.to_string()).unwrap();
        let dates = tui.date_list();
        let mut uniq = dates.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(dates.len(), uniq.len(), "dates: {dates:?}");
        assert!(dates.contains(&"2020-11-12".to_string()));
        assert!(dates.contains(&"2020-11-10".to_string()));
    }

    #[test]
    fn filter_and_palette_and_help() {
        let mut tui = tui_with_data();
        handle_key(&mut tui, key('/'));
        type_text(&mut tui, "bread");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // visible set = matches + their ancestors; every row must be in it
        let mut visible: std::collections::HashSet<grit_rs_core::model::NodeId> = tui
            .graph
            .nodes()
            .iter()
            .filter(|(_, n)| n.name.to_lowercase().contains("bread"))
            .map(|(id, _)| *id)
            .collect();
        for id in visible.clone() {
            visible.extend(tui.graph.ancestor_ids(id));
        }
        assert!(tui.rows.iter().all(|r| visible.contains(&r.id)));
        assert!(
            tui.rows
                .iter()
                .any(|r| tui.graph.get(r.id).unwrap().name == "Bread")
        );
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(tui.filter.is_none());
        handle_key(&mut tui, key('?'));
        assert!(matches!(tui.mode, Mode::Help));
        handle_key(&mut tui, key('x'));
        assert!(matches!(tui.mode, Mode::Normal));
        handle_key(&mut tui, key(':'));
        assert!(matches!(tui.mode, Mode::Palette { .. }));
        type_text(&mut tui, "quit");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        // palette quit returns true from handle_key — but here we called it through type/enter
    }

    #[test]
    fn renders_with_rgb_theme() {
        let mut tui = tui_with_data();
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let mut rgb_cells = 0usize;
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                if matches!(buf[(x, y)].fg, ratatui::style::Color::Rgb(..)) {
                    rgb_cells += 1;
                }
            }
        }
        assert!(
            rgb_cells > 50,
            "attendu de nombreuses cellules en Color::Rgb, vu {rgb_cells}"
        );
        // le logo " grit-rs " de l'en-tête est un badge MAUVE (fond plein)
        assert_eq!(buf[(2, 0)].bg, theme::MAUVE());
        assert_eq!(buf[(2, 0)].fg, theme::BASE());
    }

    #[test]
    fn renders_rounded_borders_with_icons() {
        let mut tui = tui_with_data();
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        // bordures arrondies des panneaux
        assert!(content.contains('╭') && content.contains('╯'));
        // icônes Nerd Font des titres (arbre, calendrier, logo en-tête)
        for icon in [theme::ICON_LOGO, theme::ICON_TREE, theme::ICON_CALENDAR] {
            assert!(content.contains(icon), "icône {icon:?} absente du rendu");
        }
    }

    #[test]
    fn renders_help_sections() {
        let mut tui = tui_with_data();
        tui.mode = Mode::Help;
        let backend = TestBackend::new(110, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        for key in [
            "tui-help-sec-nav",
            "tui-help-sec-tasks",
            "tui-help-sec-edit",
            "tui-help-sec-links",
            "tui-help-sec-views",
            "tui-help-sec-cal",
            "tui-help-sec-misc",
        ] {
            let title = grit_rs_core::i18n::t(key);
            assert!(
                content.contains(&title),
                "section {title} absente de l'aide"
            );
        }
        assert!(content.contains('╭'), "bordure arrondie absente");
    }

    #[test]
    fn renders_without_panic() {
        let mut tui = tui_with_data();
        tui.show_stat = true;
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        tui.mode = Mode::Help;
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        tui.mode = Mode::Input(InputState::new(
            "test".into(),
            "abc".into(),
            InputAction::AddChild,
        ));
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        tui.mode = Mode::Dates {
            items: vec!["2020-11-10".into()],
            selected: 0,
        };
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        tui.mode = Mode::Palette {
            query: "a".into(),
            selected: 0,
        };
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("2020-11-10"));
    }

    #[test]
    fn move_hide_sort_keys() {
        let mut tui = tui_with_data();
        let gpos = tui
            .rows
            .iter()
            .position(|r| {
                tui.graph
                    .get(r.id)
                    .map(|n| n.name == "Get groceries")
                    .unwrap_or(false)
            })
            .unwrap();
        let gid = tui.rows[gpos].id;
        // check the leaf "Bread" -> Completed
        let bpos = tui
            .rows
            .iter()
            .position(|r| {
                tui.graph
                    .get(r.id)
                    .map(|n| n.name == "Bread")
                    .unwrap_or(false)
            })
            .unwrap();
        tui.selected = bpos;
        let bid = tui.rows[bpos].id;
        handle_key(&mut tui, key(' '));
        assert_eq!(
            tui.graph.status(bid),
            grit_rs_core::model::Status::Completed
        );
        // C hides it
        handle_key(&mut tui, key('C'));
        assert!(tui.hide_completed);
        assert!(!tui.rows.iter().any(|r| r.id == bid));
        handle_key(&mut tui, key('C'));
        assert!(tui.rows.iter().any(|r| r.id == bid));
        // O cycles sort mode
        assert_eq!(tui.sort_mode, grit_rs_core::text::SortMode::Name);
        handle_key(&mut tui, key('O'));
        assert_eq!(tui.sort_mode, grit_rs_core::text::SortMode::Id);
        handle_key(&mut tui, key('O'));
        assert_eq!(tui.sort_mode, grit_rs_core::text::SortMode::Status);
        // m arms a move of "Do the laundry" from the date node
        let lpos = tui
            .rows
            .iter()
            .position(|r| {
                tui.graph
                    .get(r.id)
                    .map(|n| n.name == "Do the laundry")
                    .unwrap_or(false)
            })
            .unwrap();
        let lid = tui.rows[lpos].id;
        tui.selected = lpos;
        handle_key(&mut tui, key('m'));
        let date1 = tui.app.get_graph("2020-11-10").unwrap().unwrap().root_ids()[0];
        assert!(
            matches!(tui.armed, Some(Armed::Move { node, origin }) if node == lid && origin == Some(date1))
        );
        // switch view to another date and Enter on its (mock) root row: moves the task there
        tui.set_view("2020-11-12");
        tui.selected = 0;
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        let g = tui.app.get_graph("2020-11-12").unwrap().unwrap();
        let date2 = g.root_ids()[0];
        assert_eq!(g.get(lid).unwrap().parents, vec![date2]);
        let _ = gid;
    }

    #[test]
    fn graph_view() {
        let mut tui = tui_with_data();
        // select the date root (row 0) and open the graph view
        tui.selected = 0;
        handle_key(&mut tui, key('w'));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        let lay = tui.graph_layout.as_ref().unwrap();
        assert!(lay.boxes.len() >= 6); // date + 3 tasks + groceries + 2 children
        // navigate between nodes
        handle_key(&mut tui, key('j'));
        assert!(matches!(&tui.mode, Mode::Graph { sel, .. } if *sel == 1));
        handle_key(&mut tui, key('k'));
        assert!(matches!(&tui.mode, Mode::Graph { sel, .. } if *sel == 0));
        // check the selected node from the graph view
        handle_key(&mut tui, key(' '));
        let id = tui.graph_selected_id().unwrap();
        let g = tui.app.get_graph("2020-11-10").unwrap().unwrap();
        assert_eq!(g.status(id), grit_rs_core::model::Status::Completed);
        // Enter goes back to the tree rooted at the selected node
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        assert_eq!(tui.view, id.to_string());
        // w then Esc returns to normal tree view
        handle_key(&mut tui, key('w'));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
    }

    #[test]
    fn graph_view_renders() {
        let mut tui = tui_with_data();
        tui.enter_graph();
        let backend = TestBackend::new(120, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("2020-11-10"), "{content}");
        assert!(content.contains("Get groceries"), "{content}");
    }

    #[test]
    fn graph_view_toggle_all_and_ids() {
        let mut tui = tui_with_data();
        tui.selected = 0;
        handle_key(&mut tui, key('w'));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        // Default: sub-DAG of the selected root, full labels
        assert!(!tui.graph_show_all);
        assert!(!tui.graph_ids_only);
        let n_sub = tui.graph_layout.as_ref().unwrap().boxes.len();

        // Press 'a': toggle whole-database view
        handle_key(&mut tui, key('a'));
        assert!(tui.graph_show_all);
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        let n_all = tui.graph_layout.as_ref().unwrap().boxes.len();
        // Whole-DB view has at least as many boxes as the sub-DAG
        assert!(n_all >= n_sub, "all={n_all} sub={n_sub}");

        // Press 'i': toggle ID-only labels
        handle_key(&mut tui, key('i'));
        assert!(tui.graph_ids_only);
        // Layout is rebuilt; boxes still present
        assert!(!tui.graph_layout.as_ref().unwrap().boxes.is_empty());

        // Press 'a' again: back to sub-DAG
        handle_key(&mut tui, key('a'));
        assert!(!tui.graph_show_all);
        assert!(tui.graph_ids_only); // ids_only is independent

        // Press 'i' again: back to full labels
        handle_key(&mut tui, key('i'));
        assert!(!tui.graph_ids_only);

        // Esc returns to normal mode
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
    }

    #[test]
    fn tree_pane_shows_undated_roots_below_separator() {
        grit_rs_core::i18n::init(Some("fr")); // French UI strings asserted below
        let mut tui = tui_with_data(); // view = 2020-11-10 (a date)
        let r = tui.app.add_root("Undated task").unwrap();
        tui.app.add_child("Sub of undated", &r.to_string()).unwrap();
        tui.reload();
        let marker = tui.undated_marker.expect("separator expected");
        assert_eq!(tui.rows[marker].id, -1);
        assert!(tui.rows[marker + 1..].iter().any(|row| {
            tui.graph
                .get(row.id)
                .map(|n| n.name == "Undated task")
                .unwrap_or(false)
        }));
        // selected_id skips the separator but keeps mock date rows (id 0)
        tui.selected = marker;
        assert_eq!(tui.selected_id(), None);
        tui.rows.push(state::Row {
            id: 0,
            depth: 0,
            guides: vec![],
            is_last: true,
            has_children: false,
            multi_parent: false,
            date_roles: Vec::new(),
        });
        tui.selected = tui.rows.len() - 1;
        assert_eq!(tui.selected_id(), Some(0));
        // the separator renders in the tree pane
        let backend = TestBackend::new(110, 32);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = term.backend().to_string();
        assert!(content.contains("racines sans date"), "{content}");
        assert!(content.contains("Undated task"), "{content}");
        // viewing a non-date node does not show the section
        tui.set_view(&r.to_string());
        assert_eq!(tui.undated_marker, None);
    }

    #[test]
    fn add_task_on_future_mock_date_after_click() {
        use grit_rs_core::date::{self, Date};
        use ratatui::layout::Rect;
        let mut tui = tui_with_data();
        // click on a future date cell -> view becomes a mock date (id 0)
        let future = date::ymd_i32(2030, 1, 15).unwrap();
        tui.cal_cells = vec![(Rect::new(3, 4, 6, 3), future)];
        tui.handle_click(4, 5);
        assert_eq!(tui.view, "2030-01-15");
        // press 'a' on the mock date row and type a task: must not be
        // "invalid selector" (regression: parent was "0")
        handle_key(&mut tui, key('a'));
        type_text(&mut tui, "Future task");
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let g = tui.app.get_graph("2030-01-15").unwrap().unwrap();
        assert!(
            g.nodes().values().any(|n| n.name == "Future task"),
            "task not created under 2030-01-15"
        );
        // space on the mock date row is a no-op, not an error
        tui.set_view("2031-02-20");
        handle_key(&mut tui, key(' '));
        let is_err = tui.message.as_ref().map(|m| m.error).unwrap_or(false);
        assert!(!is_err, "espace sur nœud date mock ne doit pas erreur");
    }

    #[test]
    fn quit_key() {
        let mut tui = tui_with_data();
        assert!(handle_key(&mut tui, key('q')));
    }

    fn check_named(tui: &Tui, name: &str) {
        let id = tui
            .app
            .all_nodes()
            .unwrap()
            .into_iter()
            .find(|n| n.name == name)
            .unwrap()
            .id;
        tui.app.check(&id.to_string()).unwrap();
    }

    #[test]
    fn dashboard_calendar_focus_navigation() {
        use grit_rs_core::date::{self, Date};
        let mut tui = tui_with_data(); // view = 2020-11-10
        // month stats: 2020-11-10 subtree = trash, laundry, groceries, Bread, Milk
        let stats = tui.cal_month_stats();
        let s = stats.iter().find(|s| s.date == "2020-11-10").unwrap();
        assert_eq!((s.total, s.open), (5, 5));
        // BackTab cycles the focus Tree -> Calendar -> Agenda
        handle_key(
            &mut tui,
            KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
        );
        assert_eq!(tui.focus, Focus::Calendar);
        handle_key(&mut tui, key('l')); // +1 day
        assert_eq!(tui.cal_cursor, date::ymd_i32(2020, 11, 11).unwrap());
        handle_key(&mut tui, key('j')); // +7 days
        assert_eq!(tui.cal_cursor, date::ymd_i32(2020, 11, 18).unwrap());
        handle_key(&mut tui, key(']')); // +1 month (clamped day)
        assert_eq!(tui.cal_cursor, date::ymd_i32(2020, 12, 18).unwrap());
        handle_key(&mut tui, key('t')); // today
        assert_eq!(tui.cal_cursor, Tui::parse_view_date(&today()));
        handle_key(&mut tui, key('W')); // toggle week start, persisted in meta
        assert!(!tui.week_monday);
        assert_eq!(
            tui.app.meta_get("week_start").unwrap().as_deref(),
            Some("sunday")
        );
        // Enter loads the cursor's day into the tree pane
        tui.cal_cursor = date::ymd_i32(2020, 11, 12).unwrap();
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(tui.view, "2020-11-12");
        assert_eq!(tui.focus, Focus::Tree);
    }

    #[test]
    fn dashboard_agenda_focus_and_mouse_click() {
        use grit_rs_core::date::{self, Date};
        use ratatui::layout::Rect;
        let mut tui = tui_with_data();
        check_named(&tui, "Take out the trash");
        tui.app.add_child("later", "2020-11-12").unwrap();
        tui.focus = Focus::Agenda;
        let rows = tui.cal_agenda_rows();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].date, "2020-11-10");
        assert_eq!((rows[0].total, rows[0].open), (5, 4)); // trash checked
        handle_key(&mut tui, key('j')); // next agenda row
        assert_eq!(tui.agenda_sel, 1);
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(tui.view, "2020-11-12");
        assert_eq!(tui.focus, Focus::Tree);
        // mouse click on a calendar cell loads that day's tree
        let cell_date = date::ymd_i32(2020, 11, 10).unwrap();
        tui.cal_cells = vec![(Rect::new(3, 4, 6, 3), cell_date)];
        tui.handle_click(4, 5);
        assert_eq!(tui.view, "2020-11-10");
        assert_eq!(tui.cal_cursor, cell_date);
        assert_eq!(tui.focus, Focus::Tree);
        // click in the tree pane moves the selection
        tui.tree_area = Rect::new(50, 2, 40, 10);
        tui.selected = 0;
        tui.handle_click(55, 5); // row index scroll + (y - top - 1) = 2
        assert_eq!(tui.selected, 2);
    }

    #[test]
    fn undated_roots_stable_across_clicks_on_same_date() {
        use grit_rs_core::date::{self, Date};
        use ratatui::layout::Rect;
        // view = 2020-11-10 (a date node). Two undated roots sharing a
        // cross-linked child: each root's connected component then contains
        // TWO parentless nodes, which used to make the undated-roots list
        // random and duplicated on every reload.
        let mut tui = tui_with_data();
        let a = tui.app.add_root("Alpha").unwrap();
        let b = tui.app.add_root("Beta").unwrap();
        let shared = tui.app.add_root("Shared").unwrap();
        tui.app.link(&a.to_string(), &shared.to_string()).unwrap();
        tui.app.link(&b.to_string(), &shared.to_string()).unwrap();
        // click on a calendar date cell, then click again on the SAME cell
        let cell_date = date::ymd_i32(2020, 11, 10).unwrap();
        tui.cal_cells = vec![(Rect::new(3, 4, 6, 3), cell_date)];
        tui.handle_click(4, 5);
        assert_eq!(tui.view, "2020-11-10");
        let first = tui.undated_roots.clone();
        tui.handle_click(4, 5);
        let second = tui.undated_roots.clone();
        // stable across clicks, each root exactly once, in node_id order
        assert_eq!(first, second);
        assert_eq!(first, vec![a, b]);
        // the separator + both roots (with their shared child) are rendered
        let sep = tui.undated_marker.unwrap();
        assert_eq!(tui.rows[sep].id, -1);
        let names: Vec<&str> = tui.rows[sep + 1..]
            .iter()
            .map(|r| tui.graph.get(r.id).unwrap().name.as_str())
            .collect();
        assert!(names.contains(&"Alpha"));
        assert!(names.contains(&"Beta"));
        assert!(names.contains(&"Shared"));
    }

    #[test]
    fn dashboard_renders_three_panes() {
        grit_rs_core::i18n::init(Some("fr")); // French UI strings asserted below
        let mut tui = tui_with_data();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("calendrier — novembre 2020"), "{content}");
        assert!(content.contains("arbre"), "{content}");
        assert!(content.contains("agenda"), "{content}");
        assert!(content.contains("5/5"), "{content}"); // 2020-11-10 cell (subtree)
        assert!(content.contains("arbre"), "{content}");
        assert!(!tui.cal_cells.is_empty());
        assert!(tui.tree_area.width > 0);
        assert!(!tui.agenda_cells.is_empty());
    }

    #[test]
    fn theme_cycle_key_persists_and_recolors() {
        use grit_rs_core::date::{self, Date};
        grit_rs_core::i18n::init(Some("en"));
        let _ = date::parse_date("2020-11-10");
        let mut tui = tui_with_data();
        assert_eq!(theme::current_name(), "mocha"); // défaut (pas de meta, pas d'env)
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let before = terminal.backend().buffer()[(2, 0)].bg; // badge logo = MAUVE
        // touche p : cycle vers le thème suivant + persistance meta
        handle_key(&mut tui, key('p'));
        assert_eq!(theme::current_name(), "tokyo-night");
        assert_eq!(
            tui.app.meta_get("theme").unwrap().as_deref(),
            Some("tokyo-night")
        );
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let after = terminal.backend().buffer()[(2, 0)].bg;
        assert_ne!(before, after, "le badge logo doit changer de couleur");
        // la palette contient la commande theme avec le nom courant
        let labels: Vec<String> = state::PalCmd::all().iter().map(|c| c.label()).collect();
        assert!(
            labels.iter().any(|l| l.contains("tokyo-night")),
            "{labels:?}"
        );
        theme::set_current(theme::DEFAULT_THEME);
    }

    #[test]
    fn dashboard_renders_in_english() {
        grit_rs_core::i18n::init(Some("en"));
        let mut tui = tui_with_data(); // view = 2020-11-10
        let r = tui.app.add_root("Undated task").unwrap();
        tui.reload();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("calendar — November 2020"), "{content}");
        assert!(content.contains("tree"), "{content}");
        assert!(content.contains("undated roots"), "{content}");
        assert!(content.contains("5/5"), "{content}");
        // help panel in English
        tui.mode = Mode::Help;
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("help — shortcuts"), "{content}");
        assert!(content.contains("Navigation"), "{content}");
        assert!(content.contains("check / uncheck"), "{content}");
        let _ = r;
    }

    #[test]
    fn calendar_days_c1_unboxed() {
        use grit_rs_core::date;
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        // curseur déplacé sur le 12 pour que le 10 ne soit pas le curseur
        let mut tui = tui_with_data(); // vue = 2020-11-10
        tui.cal_cursor = date::parse_date("2020-11-12").unwrap();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let d = date::parse_date("2020-11-10").unwrap();
        let (cell, cd) = tui.cal_cells.iter().find(|(_, x)| *x == d).unwrap();
        assert_eq!(*cd, d);
        assert_eq!(cell.height, 3, "cellule de 3 lignes");
        // issue #61 C1 : plus de bordure — le coin n'est pas un « ╭ » et le
        // fond porte la couleur de la racine date (remplissage v2.6.0).
        assert_ne!(buf[(cell.x, cell.y)].symbol(), "╭");
        assert_eq!(buf[(cell.x, cell.y)].bg, theme::DATE_ROOT());
        // numéro « 10 » aligné à droite sur la 1re ligne, lisible sur le fond
        let row0: String = (cell.x..cell.x + cell.width)
            .map(|x| buf[(x, cell.y)].symbol().to_string())
            .collect();
        assert!(
            row0.trim_end().ends_with("10"),
            "numéro right-aligné: {row0:?}"
        );
        let num_cell = buf[(cell.x + cell.width - 1, cell.y)].clone();
        assert_eq!(num_cell.bg, theme::DATE_ROOT());
        assert_eq!(num_cell.fg, theme::BASE()); // texte lisible sur fond coloré
        // points des tâches ouvertes sur la 2e ligne (remplace le compteur)
        let row1: String = (cell.x..cell.x + cell.width)
            .map(|x| buf[(x, cell.y + 1)].symbol().to_string())
            .collect();
        assert!(row1.contains('●'), "points des ouvertes: {row1:?}");
        assert!(!row1.contains('/'), "{row1:?}");
        // jour du mois sans tâche : pas de cadre ni de remplissage racine
        let d2 = date::parse_date("2020-11-11").unwrap();
        let (cell2, _) = tui.cal_cells.iter().find(|(_, x)| *x == d2).unwrap();
        assert_ne!(buf[(cell2.x, cell2.y)].symbol(), "╭");
        assert_eq!(
            buf[(cell2.x, cell2.y)].bg,
            ratatui::style::Color::Reset,
            "pas de remplissage sans tâche"
        );
        // jour hors mois (2020-10-26) : numéro atténué aligné à droite
        let d3 = date::parse_date("2020-10-26").unwrap();
        let (cell3, _) = tui.cal_cells.iter().find(|(_, x)| *x == d3).unwrap();
        let row0_3: String = (cell3.x..cell3.x + cell3.width)
            .map(|x| buf[(x, cell3.y)].symbol().to_string())
            .collect();
        assert!(
            row0_3.trim_end().ends_with("26"),
            "numéro 26 right-aligné: {row0_3:?}"
        );
        assert_eq!(
            buf[(cell3.x + cell3.width - 1, cell3.y)].fg,
            theme::OVERLAY()
        );
        // aujourd'hui : pilule MAUVE sur le numéro (curseur déplacé ailleurs,
        // dans le mois réel pour que le jour soit dans la grille). Le curseur
        // doit rester dans le mois d'aujourd'hui (la pilule MAUVE n'est dessinée
        // que pour les jours « in_month ») : on recule d'un jour, sauf le 1er
        // du mois où l'on avance. (Fix : `today + 1` basculait dans le mois
        // suivant les derniers jours du mois et faisait échouer le test.)
        let today_d = date::parse_date(&today()).unwrap();
        tui.cal_cursor = if today_d.day() == 1 {
            today_d + date::Duration::days(1)
        } else {
            today_d - date::Duration::days(1)
        };
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let (cellt, _) = tui.cal_cells.iter().find(|(_, x)| *x == today_d).unwrap();
        let mut saw_mauve = false;
        for y in cellt.y..cellt.y + cellt.height {
            for x in cellt.x..cellt.x + cellt.width {
                if buf[(x, y)].bg == theme::MAUVE() {
                    saw_mauve = true;
                }
            }
        }
        assert!(saw_mauve, "pilule MAUVE pour aujourd'hui");
    }

    #[test]
    fn calendar_day_cell_split_diagonal_on_cross_link() {
        use grit_rs_core::date::{self, Date};
        grit_rs_core::i18n::init(Some("fr"));
        let app = App::open_in_memory().unwrap();
        let (a, _) = app.add_child("task a", "2020-11-10").unwrap();
        let p = app.add_root("proj").unwrap();
        app.link(&p.to_string(), &a.to_string()).unwrap(); // cross-link
        let mut tui = Tui::new(app, "2020-11-10".to_string());
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let d = date::parse_date("2020-11-10").unwrap();
        let (cell, _) = tui.cal_cells.iter().find(|(_, x)| *x == d).unwrap();
        // split diagonal (issue #61 : plus de bordure, le remplissage est en
        // fond) : coin haut-gauche en DATE_ROOT, coin bas-droit en UNDATED_ROOT
        assert_eq!(buf[(cell.x, cell.y)].bg, theme::DATE_ROOT());
        assert_eq!(
            buf[(cell.x + cell.width - 1, cell.y + cell.height - 1)].bg,
            theme::UNDATED_ROOT()
        );
        // intérieur rempli en bg (une des deux couleurs)
        let inner_bg = buf[(cell.x + 1, cell.y + 1)].bg;
        assert!(
            inner_bg == theme::DATE_ROOT() || inner_bg == theme::UNDATED_ROOT(),
            "bg inattendu: {inner_bg:?}"
        );
    }

    #[test]
    fn agenda_pane_lists_undated_roots_with_color() {
        grit_rs_core::i18n::init(Some("fr"));
        let mut tui = tui_with_data();
        let p = tui.app.add_root("proj").unwrap();
        let (_c, _) = tui.app.add_child("task1", &p.to_string()).unwrap();
        tui.reload();
        let items = tui.agenda_items();
        assert!(
            items
                .iter()
                .any(|it| matches!(it, state::AgendaItem::Separator))
        );
        assert!(items.iter().any(
            |it| matches!(it, state::AgendaItem::Root(r) if r.id == p && r.total == 1 && r.open == 1)
        ));
        // Enter on the undated root row opens its tree
        let root_idx = items
            .iter()
            .position(|it| matches!(it, state::AgendaItem::Root(r) if r.id == p))
            .unwrap();
        tui.agenda_sel = root_idx;
        tui.cal_agenda_open();
        assert_eq!(tui.view, p.to_string());
        // rendu : séparateur + nom de la racine, date en DATE_ROOT
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("racines sans date"), "{content}");
        assert!(content.contains("proj"), "{content}");
        let buf = terminal.backend().buffer();
        let mut saw_date_root = false;
        let mut saw_undated_root = false;
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                let c = &buf[(x, y)];
                // issue #61 : les couleurs racines du calendrier passent en fond
                // (bg) sans bordure ; l'agenda garde le fg — accepter les deux.
                if c.fg == theme::DATE_ROOT() || c.bg == theme::DATE_ROOT() {
                    saw_date_root = true;
                }
                if c.fg == theme::UNDATED_ROOT() || c.bg == theme::UNDATED_ROOT() {
                    saw_undated_root = true;
                }
            }
        }
        assert!(saw_date_root, "couleur DATE_ROOT absente du rendu");
        assert!(saw_undated_root, "couleur UNDATED_ROOT absente du rendu");
    }

    /// Isolate the config file (GRIT_CONFIG) for settings tests so they never
    /// touch the real ~/.config/grit/config.toml.
    fn isolate_config() -> (std::sync::MutexGuard<'static, ()>, tempfile::TempDir) {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        unsafe { std::env::set_var("GRIT_CONFIG", dir.path().join("config.toml")) };
        (guard, dir)
    }

    #[test]
    fn settings_view_theme_lang_toggles_persist() {
        grit_rs_core::i18n::init(Some("en"));
        let (_g, _d) = isolate_config();
        let mut tui = tui_with_data();
        // S opens the settings overlay
        handle_key(&mut tui, key('S'));
        assert!(matches!(tui.mode, Mode::Settings { sel: 0 }));
        let rows = tui.settings_rows();
        assert_eq!(rows.len(), 12);
        // the overlay renders with its title and rows
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains("Settings"), "{content}");
        assert!(content.contains("Database file"), "{content}");
        // row 0 = theme: Enter cycles and persists meta `theme`
        let before = theme::current_name().to_string();
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_ne!(theme::current_name(), before);
        assert_eq!(
            tui.app.meta_get("theme").unwrap().as_deref(),
            Some(theme::current_name())
        );
        theme::set_current(theme::DEFAULT_THEME);
        // row 1 = lang: Enter switches en -> fr, persists meta `lang`, hot re-init
        handle_key(&mut tui, key('j'));
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(grit_rs_core::i18n::current_locale(), "fr");
        assert_eq!(tui.app.meta_get("lang").unwrap().as_deref(), Some("fr"));
        grit_rs_core::i18n::init(Some("en"));
        // toggles persist: week start (row 6), hide completed (7), sort (8), pane (9),
        // holidays (10, actif par défaut → le toggle le désactive), pays des fêtes
        // (11, cycle France → UK → US, un Enter = UK)
        // rows: 0 theme, 1 lang, 2 db, 3 backend, 4 readonly, 5 backup, 6 week_start, ...
        let mut cur = 1usize; // sel is on the lang row after the previous step
        for (row, key_meta, expect) in [
            (6usize, "week_start", "sunday"),
            (7, "hide_completed", "1"),
            (8, "sort_mode", "id"),
            (9, "show_stat", "1"),
            (10, "show_holidays", "0"),
            (11, "holiday_country", "uk"),
        ] {
            for _ in cur..row {
                handle_key(&mut tui, key('j'));
            }
            cur = row;
            handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert_eq!(
                tui.app.meta_get(key_meta).unwrap().as_deref(),
                Some(expect),
                "meta {key_meta}"
            );
        }
        assert!(!tui.week_monday);
        assert!(tui.hide_completed);
        assert_eq!(tui.sort_mode, grit_rs_core::text::SortMode::Id);
        assert!(tui.show_stat);
        assert!(!tui.show_holidays);
        assert_eq!(
            tui.holiday_country,
            grit_rs_core::holidays::Country::Uk,
            "cycle pays FR → UK"
        );
        // Esc closes the overlay
        handle_key(&mut tui, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        assert!(matches!(tui.mode, Mode::Normal));
        // persisted settings are reloaded by Tui::new
        let tui2 = Tui::new(tui.app, "2020-11-10".to_string());
        assert!(!tui2.week_monday);
        assert!(tui2.hide_completed);
        assert_eq!(tui2.sort_mode, grit_rs_core::text::SortMode::Id);
        assert!(tui2.show_stat);
        assert!(!tui2.show_holidays);
        assert_eq!(tui2.holiday_country, grit_rs_core::holidays::Country::Uk);
    }

    #[test]
    fn calendar_holiday_icon_and_title_on_christmas() {
        use grit_rs_core::date;
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        let app = App::open_in_memory().unwrap();
        app.add_child("tâche", "2026-12-15").unwrap(); // matérialise la date
        let mut tui = Tui::new(app, "2026-12-15".to_string());
        // curseur sur Noël : le titre du panneau doit nommer la fête
        tui.cal_cursor = date::parse_date("2026-12-25").unwrap();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        // icône sapin (fa-tree U+F1BB) dans la cellule du 25
        assert!(
            content.contains('\u{f1bb}'),
            "icône Noël absente: {content}"
        );
        // nom localisé de la fête dans le titre du calendrier
        assert!(content.contains("Noël"), "nom de fête absent: {content}");
    }

    #[test]
    fn calendar_holiday_movable_easter_monday_2026() {
        use grit_rs_core::date;
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        let app = App::open_in_memory().unwrap();
        app.add_child("tâche", "2026-04-15").unwrap();
        let mut tui = Tui::new(app, "2026-04-15".to_string());
        // curseur hors fête : pas de suffixe de titre
        tui.cal_cursor = date::parse_date("2026-04-15").unwrap();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        // lundi de Pâques 2026 = 6 avril (computus) : icône œuf (fa-egg U+EF80),
        // une seule occurrence — le dimanche de Pâques 5 avril n'est pas férié.
        assert_eq!(content.matches('\u{ef80}').count(), 1, "{content}");
        assert!(!content.contains("Pâques"), "suffixe de titre inattendu");
    }

    #[test]
    fn calendar_holiday_toggle_off_and_cell_fallback() {
        use grit_rs_core::date;
        use grit_rs_core::holidays::Holiday;
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        let app = App::open_in_memory().unwrap();
        app.add_child("tâche", "2026-12-15").unwrap();
        let mut tui = Tui::new(app, "2026-12-15".to_string());
        tui.show_holidays = false;
        tui.cal_cursor = date::parse_date("2026-12-25").unwrap();
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(!content.contains('\u{f1bb}'), "icône malgré toggle off");
        assert!(
            !content.contains("Noël"),
            "nom malgré toggle off: {content}"
        );

        // Repli étroit : cellule de 3 colonnes pour le jour « 25 » (2 cols) —
        // 3 < 2 + 2, pas de place pour l'icône → numéro teinté couleur fête.
        let backend = TestBackend::new(8, 4);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let style = render::calendar::DayCellStyle {
                    open: 0,
                    total: 0,
                    num_st: ratatui::style::Style::default(),
                    is_cursor: false,
                    is_today: false,
                    fill: None,
                    spanning: 0,
                    is_due: false,
                    holiday: Some(Holiday::Christmas),
                };
                render::calendar::draw_day_cell(
                    f,
                    Rect::new(0, 0, 3, 3),
                    date::ymd_i32(2026, 12, 25).unwrap(),
                    &style,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_eq!(buf[(2, 0)].symbol(), "5");
        assert_eq!(buf[(2, 0)].fg, theme::holiday_color(Holiday::Christmas));
        let all: String = (0..4)
            .flat_map(|y| (0..8).map(move |x| (x, y)))
            .map(|(x, y)| buf[(x, y)].symbol())
            .collect();
        assert!(
            !all.contains('\u{f1bb}'),
            "icône inattendue en cellule étroite"
        );

        // Cellule large (10 cols) : icône en x=0 colorée, numéro à droite.
        let backend = TestBackend::new(10, 4);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let style = render::calendar::DayCellStyle {
                    open: 0,
                    total: 0,
                    num_st: ratatui::style::Style::default(),
                    is_cursor: false,
                    is_today: false,
                    fill: None,
                    spanning: 0,
                    is_due: false,
                    holiday: Some(Holiday::Christmas),
                };
                render::calendar::draw_day_cell(
                    f,
                    Rect::new(0, 0, 10, 3),
                    date::ymd_i32(2026, 12, 25).unwrap(),
                    &style,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_eq!(buf[(0, 0)].symbol(), "\u{f1bb}");
        assert_eq!(buf[(0, 0)].fg, theme::holiday_color(Holiday::Christmas));
        assert_eq!(buf[(9, 0)].symbol(), "5"); // numéro toujours aligné à droite
    }

    #[test]
    fn calendar_holiday_country_switch_changes_the_set() {
        use grit_rs_core::date;
        use grit_rs_core::holidays::Country;
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        let app = App::open_in_memory().unwrap();
        app.add_child("tâche", "2026-07-10").unwrap();
        let mut tui = Tui::new(app, "2026-07-10".to_string());
        // 160 cols : le titre avec le nom complet de la fête doit tenir.
        let backend = TestBackend::new(160, 32);
        let mut terminal = Terminal::new(backend).unwrap();

        // Défaut France : drapeau FR (U+F024) sur le 14 juillet, pas de drapeau US.
        tui.cal_cursor = date::parse_date("2026-07-14").unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains('\u{f024}'), "drapeau FR absent: {content}");
        assert!(!content.contains('\u{ef20}'), "drapeau US inattendu");
        assert!(content.contains("Fête nationale"), "titre FR: {content}");

        // Bascule US : le 4 juillet porte le drapeau US (U+EF20), le 14 juillet
        // n'est plus marqué, et le titre nomme la fête US.
        tui.holiday_country = Country::Us;
        tui.cal_cursor = date::parse_date("2026-07-04").unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains('\u{ef20}'), "drapeau US absent: {content}");
        assert!(!content.contains('\u{f024}'), "drapeau FR encore présent");
        assert!(
            content.contains("Indépendance"),
            "titre US attendu: {content}"
        );

        // Retour France : le drapeau FR réapparaît.
        tui.holiday_country = Country::France;
        tui.cal_cursor = date::parse_date("2026-07-14").unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = terminal.backend().to_string();
        assert!(content.contains('\u{f024}'), "drapeau FR absent au retour");
        assert!(!content.contains('\u{ef20}'), "drapeau US encore présent");
    }

    #[test]
    fn settings_view_backup_writes_bak_file() {
        grit_rs_core::i18n::init(Some("en"));
        let (_g, _d) = isolate_config();
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("graph.db");
        let app = App::open(&db_path).unwrap();
        app.add_child("task", "2020-11-10").unwrap();
        let mut tui = Tui::new(app, "2020-11-10".to_string());
        tui.mode = Mode::Settings { sel: 5 }; // backup row (after DbPath, Backend, Readonly)
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        let bak = dir.path().join("graph.db.bak");
        assert!(bak.exists(), "backup file missing");
        // the backup is a valid, openable database with the task in it
        let app2 = App::open(&bak).unwrap();
        assert!(app2.get_graph("2020-11-10").unwrap().is_some());
        assert!(tui.message.as_ref().map(|m| !m.error).unwrap_or(false));
    }

    #[test]
    fn graph_view_mouse_collapse_filter_and_armed_link() {
        let mut tui = tui_with_data();
        tui.selected = 0; // date root
        handle_key(&mut tui, key('w'));
        assert!(matches!(tui.mode, Mode::Graph { .. }));
        let n_all = tui.graph_layout.as_ref().unwrap().boxes.len();
        // simulate the rendered area for hit-testing
        tui.graph_area = Rect::new(1, 1, 100, 30);
        let (gpos, gx, gy, gid) = {
            let lay = tui.graph_layout.as_ref().unwrap();
            let pos = lay
                .boxes
                .iter()
                .position(|b| tui.graph.get(b.id).unwrap().name == "Get groceries")
                .unwrap();
            let b = &lay.boxes[pos];
            (pos, b.x, b.y, b.id)
        };
        tui.handle_click(1 + gx as u16 + 1, 1 + gy as u16 + 1);
        assert!(matches!(&tui.mode, Mode::Graph { sel, .. } if *sel == gpos));
        // c collapses the subtree: Bread/Milk disappear from the layout
        handle_key(&mut tui, key('c'));
        assert!(tui.graph_collapsed.contains(&gid));
        let n_collapsed = tui.graph_layout.as_ref().unwrap().boxes.len();
        assert!(n_collapsed < n_all, "{n_collapsed} vs {n_all}");
        // c again expands (re-locate the node by id: indexes shift after re-layout)
        let gpos2 = tui
            .graph_layout
            .as_ref()
            .unwrap()
            .boxes
            .iter()
            .position(|b| b.id == gid)
            .unwrap();
        if let Mode::Graph { sel, .. } = &mut tui.mode {
            *sel = gpos2;
        }
        handle_key(&mut tui, key('c'));
        assert_eq!(tui.graph_layout.as_ref().unwrap().boxes.len(), n_all);
        // drag pans the view
        handle_key(&mut tui, key('w')); // no-op safety (already in graph? w exits!)
        // note: 'w' exits graph mode; re-enter
        assert!(matches!(tui.mode, Mode::Normal));
        handle_key(&mut tui, key('w'));
        tui.graph_area = Rect::new(1, 1, 100, 30);
        tui.handle_drag(10, 10, 4, 4);
        assert!(
            matches!(&tui.mode, Mode::Graph { scroll_x, scroll_y, .. } if *scroll_x == 6 && *scroll_y == 6)
        );
        // f filters out completed tasks: check one task first
        let lay = tui.graph_layout.as_ref().unwrap().clone();
        let milk = lay
            .boxes
            .iter()
            .find(|b| tui.graph.get(b.id).unwrap().name == "Milk")
            .unwrap()
            .id;
        tui.app.check(&milk.to_string()).unwrap();
        tui.reload();
        tui.refresh_graph();
        handle_key(&mut tui, key('f'));
        assert!(tui.graph_filter_open);
        let ids: Vec<grit_rs_core::model::NodeId> = tui
            .graph_layout
            .as_ref()
            .unwrap()
            .boxes
            .iter()
            .map(|b| b.id)
            .collect();
        assert!(!ids.contains(&milk), "completed task still rendered");
        handle_key(&mut tui, key('f'));
        // L arms a link on the selected node, Enter on another node applies it
        let lay = tui.graph_layout.as_ref().unwrap().clone();
        let src = lay.boxes[0].id;
        let dst = lay.boxes[1].id;
        if let Mode::Graph { sel, .. } = &mut tui.mode {
            *sel = 0;
        }
        handle_key(&mut tui, key('L'));
        assert!(matches!(tui.armed, Some(Armed::Link(id)) if id == src));
        if let Mode::Graph { sel, .. } = &mut tui.mode {
            *sel = 1;
        }
        handle_key(&mut tui, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert!(tui.armed.is_none());
        let g = tui.app.get_graph(&src.to_string()).unwrap().unwrap();
        assert!(g.get(dst).unwrap().parents.contains(&src));
    }
    #[test]
    fn calendar_layout_stays_square_and_centered_on_large_terminals() {
        grit_rs_core::i18n::init(Some("fr"));
        for (w, h) in [(1920u16, 1080u16), (240, 67), (110, 32)] {
            let mut tui = tui_with_data(); // curseur = 2020-11-10
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
            assert!(!tui.cal_cells.is_empty(), "{w}x{h}");
            let heights: std::collections::HashSet<u16> =
                tui.cal_cells.iter().map(|(r, _)| r.height).collect();
            let widths: std::collections::HashSet<u16> =
                tui.cal_cells.iter().map(|(r, _)| r.width).collect();
            assert_eq!(
                heights.len(),
                1,
                "hauteurs hétérogènes à {w}x{h}: {heights:?}"
            );
            // Layout Ratio(1,7) répartit le reste : écart de 1 colonne max
            let cw = *widths.iter().max().unwrap();
            let cw_min = *widths.iter().min().unwrap();
            assert!(cw - cw_min <= 1, "{w}x{h}: largeurs {widths:?}");
            let ch = heights.iter().next().unwrap();
            // carré visuel : ratio largeur/hauteur proche de 2 (aspect 1:2 des
            // cellules de terminal), hauteur min 3
            assert!(*ch >= 3, "{w}x{h}: hauteur {ch}");
            let ratio = cw as f32 / *ch as f32;
            assert!(
                (1.5..=2.6).contains(&ratio),
                "{w}x{h}: cellule {cw}x{ch} pas carrée (ratio {ratio})"
            );
            // la grille ne reste pas compactée en haut : 6 semaines max, centrées
            let weeks = tui
                .cal_cells
                .iter()
                .map(|(r, _)| r.y)
                .collect::<std::collections::HashSet<_>>();
            assert!(weeks.len() <= 6, "{w}x{h}: {} semaines", weeks.len());
            let first_y = tui.cal_cells.iter().map(|(r, _)| r.y).min().unwrap();
            let last_bottom = tui
                .cal_cells
                .iter()
                .map(|(r, _)| r.y + r.height)
                .max()
                .unwrap();
            let panel_top = 2u16; // bordure + en-tête de semaine
            let panel_bottom = h - 1;
            if h > 40 {
                // grand terminal : marge verticale des deux côtés (centrage)
                assert!(
                    first_y > panel_top && last_bottom < panel_bottom,
                    "{w}x{h}: grille collée (top {first_y}, bottom {last_bottom}, panneau {panel_top}..{panel_bottom})"
                );
            }
        }
    }

    /// Issue #57 : les hints du footer ne sont jamais coupés en plein mot sur
    /// terminal étroit — segments « touche: action » conservés entiers (les
    /// plus prioritaires d'abord) puis « … » si des segments sont écartés.
    #[test]
    fn footer_hints_fit_terminal_width_without_mid_word_clipping() {
        grit_rs_core::i18n::init(Some("en"));
        let full = t!("tui-hint-tree");
        let src_segs: Vec<&str> = full
            .split("  ")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        assert!(src_segs.len() > 5, "attendu une chaîne de hints à segments");

        // largeur suffisante : chaîne rendue telle quelle
        assert_eq!(render::footer::fit_hints(&full, 500), full);

        // largeurs étroites : segments entiers uniquement + « … » final
        for w in [30u16, 50, 70, 90] {
            let fitted = render::footer::fit_hints(&full, w);
            assert!(
                ratatui::text::Line::from(fitted.as_str()).width() <= w as usize,
                "{w}: trop large: {fitted:?}"
            );
            assert!(
                fitted.ends_with('…'),
                "{w}: truncation attendue: {fitted:?}"
            );
            assert!(
                fitted.starts_with("Tab: mod"),
                "{w}: 1er segment perdu: {fitted:?}"
            );
            for seg in fitted
                .trim_end_matches('…')
                .split("  ")
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                assert!(
                    src_segs.contains(&seg),
                    "{w}: segment partiel/inconnu: {seg:?}"
                );
            }
        }

        // rendu réel (TestBackend) : la ligne des hints tient dans la largeur
        // et correspond exactement à fit_hints
        for w in [60u16, 80, 120, 400] {
            let mut tui = tui_with_data(); // focus Tree par défaut
            let backend = TestBackend::new(w, 30);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
            let buf = terminal.backend().buffer();
            let y = buf.area.height - 1; // footer = 2 lignes, hints = dernière
            let mut row = String::new();
            for x in 0..buf.area.width {
                row.push_str(buf[(x, y)].symbol());
            }
            let row = row.trim_end();
            assert!(
                ratatui::text::Line::from(row).width() <= w as usize,
                "{w}: débordement: {row:?}"
            );
            let expected = render::footer::fit_hints(&t!("tui-hint-tree"), w);
            assert_eq!(row, expected.trim_end(), "{w}: rendu != fit_hints");
        }
    }

    /// Issue #59 : badge discret « ⇄ N » (N = nombre de parents) sur les
    /// nœuds multi-parents dans l'arbre ; absent pour les nœuds à parent
    /// unique.
    #[test]
    fn tree_multi_parent_badge_shows_parent_count() {
        grit_rs_core::i18n::init(Some("en"));
        let app = App::open_in_memory().unwrap();
        app.add_child("Get groceries", "2020-11-10").unwrap(); // parent unique (la date)
        let proj = app.add_root("Proj").unwrap();
        let (task, _) = app.add_child("Task", "2020-11-10").unwrap();
        app.link(&proj.to_string(), &task.to_string()).unwrap(); // 2e parent
        let mut tui = Tui::new(app, "2020-11-10".to_string());

        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let mut rows: Vec<String> = Vec::new();
        for y in 0..buf.area.height {
            let mut row = String::new();
            for x in 0..buf.area.width {
                row.push_str(buf[(x, y)].symbol());
            }
            rows.push(row);
        }
        // « Task » a 2 parents (la date + Proj) : visible sous la date ET sous
        // Proj dans la section racines sans date → 2 badges « ⇄ 2 »
        let badges: usize = rows.iter().map(|r| r.matches("⇄ 2").count()).sum();
        assert_eq!(badges, 2, "attendu 2 badges ⇄ 2, lignes: {rows:?}");
        // « Get groceries » (parent unique) : aucun badge sur sa ligne
        let groceries = rows.iter().find(|r| r.contains("Get groceries")).unwrap();
        assert!(!groceries.contains('⇄'), "badge inattendu: {groceries:?}");

        // contrôle : sans 2e parent, aucun badge nulle part
        let app2 = App::open_in_memory().unwrap();
        app2.add_child("Get groceries", "2020-11-10").unwrap();
        app2.add_child("Task", "2020-11-10").unwrap();
        let mut tui2 = Tui::new(app2, "2020-11-10".to_string());
        let backend2 = TestBackend::new(110, 32);
        let mut terminal2 = Terminal::new(backend2).unwrap();
        terminal2.draw(|f| render::draw(&mut tui2, f)).unwrap();
        let buf2 = terminal2.backend().buffer();
        let mut n2 = 0;
        for y in 0..buf2.area.height {
            let mut row = String::new();
            for x in 0..buf2.area.width {
                row.push_str(buf2[(x, y)].symbol());
            }
            n2 += row.matches('⇄').count();
        }
        assert_eq!(n2, 0, "aucun badge attendu sans multi-parent");
    }

    /// Issue #60 variante H2 : onglets de mods centrés, nœud de vue à gauche
    /// près du logo, zone droite filtrée à la largeur (plus de débordement).
    #[test]
    fn header_h2_tabs_centered_and_right_zone_filtered() {
        grit_rs_core::i18n::init(Some("fr"));
        let header_row = |tui: &mut Tui, w: u16| -> String {
            let backend = TestBackend::new(w, 30);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal.draw(|f| render::draw(tui, f)).unwrap();
            let buf = terminal.backend().buffer();
            let mut s = String::new();
            for x in 0..buf.area.width {
                s.push_str(buf[(x, 0)].symbol());
            }
            s.trim_end().to_string()
        };
        let mut tui = tui_with_data(); // vue = 2020-11-10, focus Tree
        // 120 cols : tout visible, ordre H2 (logo < date < onglets < focus)
        let row = header_row(&mut tui, 120);
        let i_logo = row.find("grit-rs").unwrap();
        let i_date = row.find("2020-11-10").unwrap();
        let i_tabs = row.find("dashboard").unwrap();
        let i_focus = row.find(" arbre ").unwrap();
        assert!(
            i_logo < i_date && i_date < i_tabs && i_tabs < i_focus,
            "ordre H2: {row:?}"
        );
        assert!(row.contains("tri:"), "tri visible à 120 cols: {row:?}");
        assert!(row.contains("aide"), "aide visible à 120 cols: {row:?}");
        // onglets centrés : centre du bloc onglets proche du centre du terminal
        let tabs_center = i_tabs + "dashboard  graphe  réglages".len() / 2;
        assert!(
            (50..=70).contains(&tabs_center),
            "onglets pas centrés (centre {tabs_center}): {row:?}"
        );
        // 70 cols : zone droite filtrée — aide et tri retirés, focus conservé,
        // fin de ligne sur un span complet (pas de coupure en plein mot)
        let row70 = header_row(&mut tui, 70);
        assert!(!row70.contains("aide"), "aide filtrée à 70 cols: {row70:?}");
        assert!(!row70.contains("tri:"), "tri filtré à 70 cols: {row70:?}");
        assert!(
            row70.contains("arbre"),
            "focus conservé à 70 cols: {row70:?}"
        );
        assert!(
            row70.ends_with("arbre"),
            "fin de ligne sur span complet: {row70:?}"
        );
    }

    /// Issue #60 variante N1 : sous ~90 cols, l'arbre occupe toute la hauteur
    /// à gauche et la colonne droite affiche la bande semaine + l'agenda (le
    /// mois est replié) ; au-delà, le layout large est inchangé.
    #[test]
    fn dashboard_narrow_week_strip_below_90_cols() {
        use grit_rs_core::date;
        grit_rs_core::i18n::init(Some("fr"));
        let mut tui = tui_with_data();
        tui.cal_cursor = Tui::parse_view_date("2020-11-10");
        // large (100 cols) : la grille mensuelle est rendue
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        assert!(
            tui.cal_cells.len() > 7,
            "grille mensuelle attendue à 100 cols: {} cellules",
            tui.cal_cells.len()
        );
        // étroit (80 cols) : bande semaine = 7 cellules, semaine du curseur
        let backend = TestBackend::new(80, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        assert_eq!(
            tui.cal_cells.len(),
            7,
            "bande semaine = 7 cellules à 80 cols: {:?}",
            tui.cal_cells.len()
        );
        // semaine du 2020-11-10 (mardi) en week_start lundi : 09 → 15 nov
        let first = tui.cal_cells[0].1;
        let last = tui.cal_cells[6].1;
        assert_eq!(date::format_date(&first).to_string(), "2020-11-09");
        assert_eq!(date::format_date(&last).to_string(), "2020-11-15");
        // l'agenda est rendu dans la colonne droite et le mois est replié
        let buf = terminal.backend().buffer();
        let mut all = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                all.push_str(buf[(x, y)].symbol());
            }
        }
        assert!(all.contains("agenda"), "agenda présent à 80 cols");
        assert!(
            !all.contains("novembre 2020"),
            "titre du mois absent à 80 cols (replié)"
        );
    }

    /// Issue #61 C1 : cellule de jour sans bordure, numéro aligné à droite,
    /// points des ouvertes, fond SURFACE0, pilule MAUVE pour aujourd'hui.
    #[test]
    fn calendar_day_cell_c1_no_border_dots_and_today_pill() {
        use grit_rs_core::date;
        theme::init(None, None);
        // cellule normale avec 2 ouvertes / 5 total
        let backend = TestBackend::new(12, 4);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let style = render::calendar::DayCellStyle {
                    open: 2,
                    total: 5,
                    num_st: ratatui::style::Style::default(),
                    is_cursor: false,
                    is_today: false,
                    fill: None,
                    spanning: 0,
                    is_due: false,
                    holiday: None,
                };
                render::calendar::draw_day_cell(
                    f,
                    Rect::new(0, 0, 10, 4),
                    date::ymd_i32(2020, 11, 3).unwrap(),
                    &style,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let mut s = String::new();
        for y in 0..4 {
            for x in 0..10 {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        assert!(
            !s.contains('╭') && !s.contains('│') && !s.contains('╰') && !s.contains('─'),
            "cellule sans bordure: {s:?}"
        );
        assert!(s.contains("●●"), "points des ouvertes: {s:?}");
        assert!(s.contains('3'), "numéro du jour: {s:?}");
        assert_eq!(buf[(0, 0)].bg, theme::SURFACE0(), "fond C1: {s:?}");

        // pilule MAUVE pour aujourd'hui (numéro aligné à droite en x=9)
        let backend = TestBackend::new(12, 4);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let style = render::calendar::DayCellStyle {
                    open: 1,
                    total: 3,
                    num_st: ratatui::style::Style::default(),
                    is_cursor: false,
                    is_today: true,
                    fill: None,
                    spanning: 0,
                    is_due: false,
                    holiday: None,
                };
                render::calendar::draw_day_cell(
                    f,
                    Rect::new(0, 0, 10, 4),
                    date::ymd_i32(2020, 11, 3).unwrap(),
                    &style,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_eq!(buf[(9, 0)].bg, theme::MAUVE(), "pilule today");
        assert_eq!(buf[(9, 0)].fg, theme::BASE(), "texte lisible sur pilule");
    }

    /// Issue #61 C1 : la grille mensuelle ne dessine plus de boîtes par jour
    /// et conserve le hit-testing (cal_cells).
    #[test]
    fn calendar_month_grid_c1_no_day_boxes() {
        grit_rs_core::i18n::init(Some("fr"));
        theme::init(None, None);
        let mut tui = tui_with_data();
        tui.cal_cursor = Tui::parse_view_date("2020-11-10");
        let backend = TestBackend::new(110, 32);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        assert!(!tui.cal_cells.is_empty(), "hit-testing conservé");
        let buf = terminal.backend().buffer();
        // intérieur du panneau calendrier (colonne droite) : plus aucun
        // caractère de bordure de cellule
        let x0 = 110 * 58 / 100 + 2; // après la bordure du panneau calendrier
        let mut interior = String::new();
        for y in 2..30 {
            for x in x0..108 {
                interior.push_str(buf[(x, y)].symbol());
            }
        }
        assert!(
            !interior.contains('╭') && !interior.contains('│') && !interior.contains('╰'),
            "grille sans boîtes de jour"
        );
        // les tâches du 2020-11-10 (démo) produisent des points ●
        assert!(interior.contains('●'), "points des ouvertes présents");
    }

    #[test]
    fn agenda_narrow_keeps_progress_bar_visible() {
        // issue #60b/#61 : en panneau étroit (<90 cols), un préfixe long
        // (« ma 2026-12-29 (aujourd'hui) ») ne doit pas clipper la barre et
        // le compteur de l'agenda — le préfixe est raccourci à la place.
        grit_rs_core::i18n::init(Some("fr"));
        let app = App::open_in_memory().unwrap();
        let today = today();
        app.add_child("Take out the trash", &today).unwrap();
        app.add_child("Do the laundry", &today).unwrap();
        let mut tui = Tui::new(app, today.clone());
        tui.cal_cursor = Tui::parse_view_date(&today);
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|f| render::draw(&mut tui, f)).unwrap();
        let buf = terminal.backend().buffer();
        let content: String = (0..24)
            .map(|y| {
                (0..80)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            content.contains("▱▱▱▱▱"),
            "barre de progression visible en étroit:\n{content}"
        );
        assert!(
            content.contains("2/2"),
            "compteur open/total visible en étroit:\n{content}"
        );
    }

    /// Issue #62 : une tâche déclarée X + échéance Y produit des lignes
    /// d'agenda sur les jours strictement intermédiaires (annotation
    /// « en cours »), le jour Y porte le marqueur d'échéance, et les
    /// compteurs restent ceux des descendants directs.
    #[test]
    fn agenda_interval_days_and_due_marker() {
        let app = App::open_in_memory().unwrap();
        let (task, _) = app.add_child("Dossier", "2020-11-10").unwrap();
        app.add_child("Rapport", "2020-11-15").unwrap();
        // échéance : rôle `due` par défaut (la tâche a déjà une déclarée).
        app.link("2020-11-15", &task.to_string()).unwrap();
        let tui = Tui::new(app, "2020-11-10".to_string());
        let items = tui.agenda_items();
        let days: Vec<&state::AgendaDay> = items
            .iter()
            .filter_map(|it| match it {
                state::AgendaItem::Date(d) => Some(d),
                _ => None,
            })
            .collect();
        // 10 (direct) + 11..14 (intervalle) + 15 (direct + échéance) = 6 jours.
        assert_eq!(days.len(), 6, "{days:?}");
        assert_eq!(days[0].day, "2020-11-10");
        assert!(
            days[0].direct.is_some() && !days[0].is_due && days[0].spanning.is_empty(),
            "jour X : direct seulement: {:?}",
            days[0]
        );
        for d in &days[1..5] {
            assert!(
                d.direct.is_none(),
                "jour intermédiaire sans nœud date: {d:?}"
            );
            assert_eq!(d.spanning.len(), 1, "une tâche en cours: {d:?}");
            assert_eq!(d.spanning[0].due, "2020-11-15");
            assert_eq!(d.spanning[0].id, task);
            assert!(!d.is_due);
        }
        assert_eq!(days[5].day, "2020-11-15");
        assert!(
            days[5].direct.is_some() && days[5].is_due && days[5].spanning.is_empty(),
            "jour Y : direct + marqueur échéance: {:?}",
            days[5]
        );
    }

    /// Issue #62 : rendu de l'agenda — annotation « dont N en cours
    /// (échéance JJ/MM) · #id » sur les jours intermédiaires et marqueur
    /// « (échéance) » sur le jour Y, compteurs directs inchangés.
    #[test]
    fn agenda_interval_rendering_fr() {
        grit_rs_core::i18n::init(Some("fr"));
        let app = App::open_in_memory().unwrap();
        let (task, _) = app.add_child("Dossier", "2020-11-10").unwrap();
        app.add_child("Rapport", "2020-11-15").unwrap();
        app.link("2020-11-15", &task.to_string()).unwrap();
        let mut tui = Tui::new(app, "2020-11-10".to_string());
        let backend = TestBackend::new(160, 32);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = term.backend().to_string();
        // Jour intermédiaire : annotation complète.
        let line = content
            .lines()
            .find(|l| l.contains("2020-11-11"))
            .expect("ligne du jour intermédiaire");
        assert!(line.contains("dont 1 en cours"), "annotation: {line}");
        assert!(line.contains("(échéance 15/11)"), "échéance: {line}");
        assert!(
            line.contains(&format!("#{}", task)),
            "id de la tâche: {line}"
        );
        // Jour Y : marqueur « (échéance) » + compteurs des descendants directs.
        let line = content
            .lines()
            .find(|l| l.contains("2020-11-15"))
            .expect("ligne du jour d'échéance");
        assert!(line.contains("(échéance)"), "marqueur échéance: {line}");
        assert!(line.contains("2/2"), "compteurs directs: {line}");
    }

    /// Issue #62 : badge ⇄ étendu dans l'arbre — dans l'arbre du jour X on ne
    /// montre que l'échéance Y, dans l'arbre du jour Y que la déclarée X
    /// (la date de la vue est exclue du badge).
    #[test]
    fn tree_badge_extended_interval() {
        grit_rs_core::i18n::init(Some("fr"));
        let app = App::open_in_memory().unwrap();
        let (task, _) = app.add_child("Dossier", "2020-11-10").unwrap();
        app.add_child("Rapport", "2020-11-15").unwrap();
        app.link("2020-11-15", &task.to_string()).unwrap();
        let mut tui = Tui::new(app, "2020-11-10".to_string());
        // Arbre du jour X (déclarée) : le badge montre l'échéance Y.
        let backend = TestBackend::new(120, 32);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = term.backend().to_string();
        let line = content
            .lines()
            .find(|l| l.contains("Dossier"))
            .expect("ligne de la tâche dans l'arbre du jour X");
        assert!(line.contains('⇄'), "badge présent: {line}");
        assert!(line.contains("15/11"), "échéance affichée: {line}");
        assert!(!line.contains("10/11"), "date de la vue exclue: {line}");
        // Arbre du jour Y (échéance) : le badge montre la déclarée X.
        tui.set_view("2020-11-15");
        let backend = TestBackend::new(120, 32);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render::draw(&mut tui, f)).unwrap();
        let content = term.backend().to_string();
        let line = content
            .lines()
            .find(|l| l.contains("Dossier"))
            .expect("ligne de la tâche dans l'arbre du jour Y");
        assert!(line.contains('⇄'), "badge présent: {line}");
        assert!(line.contains("10/11"), "déclarée affichée: {line}");
        assert!(!line.contains("15/11"), "date de la vue exclue: {line}");
    }

    /// Issue #62 : marqueurs calendrier ○ (tâches d'intervalle en cours) et
    /// ◆ (jour d'échéance) aux côtés des ● des tâches directes.
    #[test]
    fn calendar_interval_markers() {
        use grit_rs_core::date;
        theme::init(None, None);
        let backend = TestBackend::new(12, 4);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let style = render::calendar::DayCellStyle {
                    open: 1,
                    total: 2,
                    num_st: ratatui::style::Style::default(),
                    is_cursor: false,
                    is_today: false,
                    fill: None,
                    spanning: 2,
                    is_due: true,
                    holiday: None,
                };
                render::calendar::draw_day_cell(
                    f,
                    Rect::new(0, 0, 10, 4),
                    date::ymd_i32(2020, 11, 3).unwrap(),
                    &style,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        let mut s = String::new();
        for y in 0..4 {
            for x in 0..10 {
                s.push_str(buf[(x, y)].symbol());
            }
            s.push('\n');
        }
        assert!(s.contains('●'), "tâches directes: {s:?}");
        assert!(s.contains("○○"), "tâches d'intervalle: {s:?}");
        assert!(s.contains('◆'), "jour d'échéance: {s:?}");
    }
}
