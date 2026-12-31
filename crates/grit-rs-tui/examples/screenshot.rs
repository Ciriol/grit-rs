//! Generate a screenshot of the TUI dashboard as SVG (convert to PNG with
//! `rsvg-convert -w 1100 -o assets/tui-dashboard.png assets/tui-dashboard.svg`).
//!
//! Usage: cargo run -p grit-rs-tui --example screenshot -- [output.svg]

use std::fmt::Write as _;

use grit_rs_core::app::App;
use grit_rs_core::date::{self, Duration};
use grit_rs_core::model::today;
use grit_rs_tui::render;
use grit_rs_tui::state::Tui;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

const W: u16 = 110;
const H: u16 = 32;
const CELL_W: u16 = 9;
const CELL_H: u16 = 18;
const FONT: u16 = 15;
const BG: &str = "#1e1e2e";
const DEFAULT_FG: &str = "#cdd6f4";

fn color_hex(c: Color) -> String {
    match c {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Reset => DEFAULT_FG.to_string(),
        // 16-color fallback (not used by the TUI theme, but stay safe)
        other => format!("{other:?}"),
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn main() -> anyhow::Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/tui-dashboard.svg".to_string());

    // Demo dataset around today (temp database file).
    let db = std::env::temp_dir().join(format!("grit-rs-screenshot-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&db);
    let app = App::open(&db)?;
    let today = today();
    // today() produit toujours une date ISO valide : parse_date ne peut pas échouer.
    let today_d = date::parse_date(&today).expect("today() est une date ISO valide");
    let yesterday = date::format_date(&(today_d - Duration::days(1))).to_string();
    let tomorrow = date::format_date(&(today_d + Duration::days(1))).to_string();
    let (trash, _) = app.add_child("Take out the trash", &today)?;
    app.check(&trash.to_string())?;
    app.add_child("Do the laundry", &today)?;
    let (groceries, _) = app.add_child("Get groceries", &today)?;
    app.add_child("Bread", &groceries.to_string())?;
    app.add_child("Milk", &groceries.to_string())?;
    app.add_child("Call the dentist", &yesterday)?;
    app.add_child("Review pull requests", &tomorrow)?;
    app.add_root("Someday: learn Rust macro_rules")?;

    let mut tui = Tui::new(app, today.clone());
    tui.cal_cursor = Tui::parse_view_date(&today);

    let backend = TestBackend::new(W, H);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|f| render::draw(&mut tui, f))?;

    let buf = terminal.backend().buffer();
    let mut svg = String::new();
    writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">"#,
        W * CELL_W,
        H * CELL_H,
        W * CELL_W,
        H * CELL_H
    )?;
    writeln!(
        svg,
        r#"<rect width="100%" height="100%" fill="{BG}" rx="8"/>"#
    )?;
    writeln!(
        svg,
        r#"<style>text {{ font-family: 'JetBrains Mono', 'Fira Code', monospace; font-size: {FONT}px; }}</style>"#
    )?;
    for y in 0..H {
        let mut x = 0u16;
        while x < W {
            let cell = &buf[(x, y)];
            let fg = color_hex(cell.fg);
            let bg = match cell.bg {
                Color::Rgb(..) => color_hex(cell.bg),
                _ => String::new(),
            };
            let bold = cell.modifier.contains(ratatui::style::Modifier::BOLD);
            // run of cells sharing the same style
            let mut run = String::new();
            let mut run_w = 0u16;
            while x + run_w < W {
                let c = &buf[(x + run_w, y)];
                let same = color_hex(c.fg) == fg
                    && (match c.bg {
                        Color::Rgb(..) => color_hex(c.bg) == bg,
                        _ => bg.is_empty(),
                    })
                    && c.modifier.contains(ratatui::style::Modifier::BOLD) == bold;
                if !same {
                    break;
                }
                run.push_str(c.symbol());
                run_w += 1;
            }
            if !run.trim().is_empty() || !bg.is_empty() {
                if !bg.is_empty() {
                    writeln!(
                        svg,
                        r#"<rect x="{}" y="{}" width="{}" height="{CELL_H}" fill="{bg}"/>"#,
                        x * CELL_W,
                        y * CELL_H,
                        run_w * CELL_W
                    )?;
                }
                if !run.trim().is_empty() {
                    let weight = if bold { r#" font-weight="bold""# } else { "" };
                    writeln!(
                        svg,
                        r#"<text x="{}" y="{}" fill="{fg}"{weight}>{}</text>"#,
                        x * CELL_W,
                        y * CELL_H + FONT,
                        esc(&run)
                    )?;
                }
            }
            x += run_w.max(1);
        }
    }
    writeln!(svg, "</svg>")?;
    std::fs::create_dir_all("assets")?;
    std::fs::write(&out, svg)?;
    println!("wrote {out}");
    Ok(())
}
