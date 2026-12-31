//! Generate TUI screenshots as SVG (convert to PNG with `rsvg-convert`).
//!
//! Usage:
//!   cargo run -p grit-rs-tui --example screenshot -- [output.svg] [width] [lang]
//!       Dashboard panel only (legacy mode, used for the README shot).
//!       Optional width in columns (default 110) and language (default: the
//!       bundle follows the environment, as before).
//!   cargo run -p grit-rs-tui --example screenshot -- pack <lang> <outdir>
//!       Every panel for one language (`en`, `fr`, `ja`):
//!       `<outdir>/<panel>-<lang>.svg`. The demo dataset, the UI language
//!       and the holiday country are localized per language; the calendar
//!       shot centers on the country's next holiday (icon + name in the
//!       title) with a demo task under it.
//!
//! Panels: dashboard, tree, calendar, agenda, graph, settings, help, palette.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use grit_rs_core::app::App;
use grit_rs_core::date::{self, Date, Duration, today_or_utc};
use grit_rs_core::holidays::{Country, holiday_on};
use grit_rs_tui::render;
use grit_rs_tui::state::{Focus, Mode, Tui};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

const W: u16 = 110;
const H: u16 = 40;
/// L'écran d'aide est dense (deux colonnes + notes) : terminal plus grand.
const HELP_W: u16 = 130;
const HELP_H: u16 = 56;
const CELL_W: u16 = 9;
const CELL_H: u16 = 18;
const FONT: u16 = 15;
const BG: &str = "#1e1e2e";
const DEFAULT_FG: &str = "#cdd6f4";

/// Panels capturés en mode `pack`, dans l'ordre d'affichage du site.
const PANELS: [&str; 8] = [
    "dashboard",
    "tree",
    "calendar",
    "agenda",
    "graph",
    "settings",
    "help",
    "palette",
];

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

/// Pays des fêtes affiché selon la langue (cohérent avec la page du site).
/// "jp" passe par from_meta : Country::Japan n'existe qu'après la PR #68
/// (fêtes japonaises) — avant elle, from_meta retombe sur le défaut France.
fn country_for(lang: &str) -> Country {
    match lang {
        "fr" => Country::France,
        "ja" => Country::from_meta("jp"),
        _ => Country::Us,
    }
}

/// Noms des tâches de démo, traduits par langue (ordre fixe, voir demo_app).
fn demo_names(lang: &str) -> [&'static str; 8] {
    match lang {
        "fr" => [
            "Sortir les poubelles",
            "Faire la lessive",
            "Faire les courses",
            "Pain",
            "Lait",
            "Appeler le dentiste",
            "Relire les pull requests",
            "Un jour : apprendre Rust macro_rules",
        ],
        "ja" => [
            "ゴミ出し",
            "洗濯をする",
            "買い物に行く",
            "パン",
            "牛乳",
            "歯医者に電話する",
            "PRをレビューする",
            "いつか: Rustのmacro_rulesを学ぶ",
        ],
        _ => [
            "Take out the trash",
            "Do the laundry",
            "Get groceries",
            "Bread",
            "Milk",
            "Call the dentist",
            "Review pull requests",
            "Someday: learn Rust macro_rules",
        ],
    }
}

/// Prochaine fête du pays strictement plus de 7 jours après `from`
/// (dans les ~4 mois suivants) — le shoot calendrier se centre dessus.
fn next_holiday(country: Country, from: Date) -> Option<Date> {
    (8..120)
        .map(|i| from + Duration::days(i))
        .find(|d| holiday_on(country, *d).is_some())
}

/// Jeu de démo autour d'aujourd'hui (base temporaire).
/// Avec `with_holiday`, ajoute une tâche sous la prochaine fête du pays
/// (nommée d'après la fête, dans la langue courante) et retourne sa date.
fn demo_app(lang: &str, with_holiday: bool) -> anyhow::Result<(App, Option<Date>)> {
    let dir = std::env::temp_dir().join("grit-rs-demo");
    std::fs::create_dir_all(&dir)?;
    let db = dir.join("graph.db");
    let _ = std::fs::remove_file(&db);
    let app = App::open(&db)?;
    let today = today_or_utc();
    // today() produit toujours une date ISO valide : parse_date ne peut pas échouer.
    let today_d = date::parse_date(&today).expect("today() est une date ISO valide");
    let yesterday = date::format_date(&(today_d - Duration::days(1))).unwrap_or_default();
    let tomorrow = date::format_date(&(today_d + Duration::days(1))).unwrap_or_default();
    let n = demo_names(lang);
    let (trash, _) = app.add_child(n[0], &today)?;
    app.check(&trash.to_string())?;
    app.add_child(n[1], &today)?;
    let (groceries, _) = app.add_child(n[2], &today)?;
    app.add_child(n[3], &groceries.to_string())?;
    app.add_child(n[4], &groceries.to_string())?;
    app.add_child(n[5], &yesterday)?;
    app.add_child(n[6], &tomorrow)?;
    app.add_root(n[7])?;
    let mut holiday = None;
    if with_holiday {
        let country = country_for(lang);
        if let Some(d) = next_holiday(country, today_d) {
            let name = holiday_on(country, d)
                .map(|h| grit_rs_core::i18n::t(h.name_key()))
                .expect("next_holiday ne retourne que des fêtes existantes");
            let d_s = date::format_date(&d).unwrap_or_default();
            app.add_child(&name, &d_s)?;
            holiday = Some(d);
        }
    }
    Ok((app, holiday))
}

/// Configure l'état Tui pour le panel demandé.
fn configure(tui: &mut Tui, panel: &str, lang: &str, holiday: Option<Date>) {
    tui.holiday_country = country_for(lang);
    match panel {
        "tree" => tui.show_stat = true,
        "calendar" => {
            tui.focus = Focus::Calendar;
            if let Some(d) = holiday {
                tui.cal_cursor = d;
            }
        }
        "agenda" => tui.focus = Focus::Agenda,
        "graph" => {
            tui.graph_show_all = true;
            tui.enter_graph();
        }
        // ligne « pays des fêtes » (index 11 dans settings_rows)
        "settings" => tui.mode = Mode::Settings { sel: 11 },
        "help" => tui.mode = Mode::Help,
        "palette" => {
            tui.mode = Mode::Palette {
                query: String::new(),
                selected: 0,
            }
        }
        _ => {} // dashboard : état par défaut
    }
}

/// Rend le Tui dans un terminal de test `w`×`h` et écrit le SVG dans `out`.
fn render_svg(tui: &mut Tui, out: &Path, w: u16, h: u16) -> anyhow::Result<()> {
    let backend = TestBackend::new(w, h);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|f| render::draw(tui, f))?;

    let buf = terminal.backend().buffer();
    let mut svg = String::new();
    writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">"#,
        w * CELL_W,
        h * CELL_H,
        w * CELL_W,
        h * CELL_H
    )?;
    writeln!(
        svg,
        r#"<rect width="100%" height="100%" fill="{BG}" rx="8"/>"#
    )?;
    writeln!(
        svg,
        r#"<style>text {{ font-family: 'JetBrains Mono', 'Fira Code', monospace; font-size: {FONT}px; }}</style>"#
    )?;
    for y in 0..h {
        let mut x = 0u16;
        while x < w {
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
            while x + run_w < w {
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
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, svg)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("pack") {
        let lang = args.get(1).map(String::as_str).unwrap_or("en");
        let outdir = args
            .get(2)
            .map(String::as_str)
            .unwrap_or("site/assets/shots");
        grit_rs_core::i18n::init(Some(lang));
        let today = today_or_utc();
        for panel in PANELS {
            let (app, holiday) = demo_app(lang, true)?;
            let mut tui = Tui::new(app, today.clone());
            tui.cal_cursor = Tui::parse_view_date(&today);
            configure(&mut tui, panel, lang, holiday);
            let (w, h) = if panel == "help" {
                (HELP_W, HELP_H)
            } else {
                (W, H)
            };
            let out = PathBuf::from(outdir).join(format!("{panel}-{lang}.svg"));
            render_svg(&mut tui, &out, w, h)?;
        }
    } else {
        // Mode legacy : un seul shoot dashboard. Args optionnels :
        // [out.svg] [largeur en colonnes] [langue]. Sans langue, le bundle
        // suit l'environnement (comportement d'origine).
        let out = args
            .first()
            .map(String::as_str)
            .unwrap_or("assets/tui-dashboard.svg");
        let w: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(W);
        let lang = args.get(2).map(String::as_str);
        if let Some(l) = lang {
            grit_rs_core::i18n::init(Some(l));
        }
        let (app, _) = demo_app(lang.unwrap_or("en"), false)?;
        let today = today_or_utc();
        let mut tui = Tui::new(app, today.clone());
        tui.cal_cursor = Tui::parse_view_date(&today);
        render_svg(&mut tui, Path::new(out), w, H)?;
    }
    Ok(())
}
