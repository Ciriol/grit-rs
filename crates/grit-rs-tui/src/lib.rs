//! Interactive TUI (ratatui + crossterm).

mod keys;
pub mod plugin;
pub mod render;
pub mod state;
pub mod theme;

use std::io;
use std::time::Duration;

use crossterm::event::{
    EnableMouseCapture, Event, KeyEventKind, MouseButton, MouseEventKind, poll, read,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use grit_rs_core::app::App;
use grit_rs_core::config::BackendConfig;
use grit_rs_core::date::today_or_utc;
use grit_rs_core::plugin::PluginError;
use grit_rs_core::t;

use keys::handle_key;
use state::Tui;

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
    let mut tui = Tui::new(app, today_or_utc());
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
    let today = today_or_utc();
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

#[cfg(test)]
#[allow(clippy::unwrap_used, deprecated)]
mod tests;
