//! grit-rs — racine de composition : enregistre les plugins (CLI de grit-rs-cli,
//! plugin TUI de grit-rs-tui) et dispatch. Toute la logique est dans les crates
//! du workspace (grit-rs-core, grit-rs-cli, grit-rs-tui).

use std::path::PathBuf;

use clap::{Arg, Command};

use grit_rs_core::plugin::{CliPlugin, UiPlugin};

fn main() -> anyhow::Result<()> {
    let mut cli_plugins: Vec<Box<dyn CliPlugin>> = grit_rs_cli::plugins::all();
    cli_plugins.push(Box::new(grit_rs_tui::plugin::TuiCliPlugin));
    let ui = grit_rs_tui::plugin::TuiUiPlugin;

    let mut cmd = Command::new("grit-rs")
        .version(env!("CARGO_PKG_VERSION"))
        .about("A multitree-based personal task manager with an interactive TUI and CLI (Rust)")
        .arg(
            Arg::new("db")
                .long("db")
                .env("GRIT_DB")
                .global(true)
                .value_parser(clap::value_parser!(PathBuf))
                .help(
                    "Path to the SQLite database (default: ~/.config/grit/graph.db, env GRIT_DB)",
                ),
        )
        .arg(
            Arg::new("lang")
                .long("lang")
                .env("GRIT_LANG")
                .global(true)
                .help("UI language (available: en, fr; default: en)"),
        );
    for p in &cli_plugins {
        for c in p.commands() {
            cmd = cmd.subcommand(c);
        }
    }

    let m = cmd.clone().get_matches();
    let lang = m.get_one::<String>("lang").cloned();
    grit_rs_core::i18n::init(lang.as_deref());
    let path = m
        .get_one::<PathBuf>("db")
        .cloned()
        .unwrap_or_else(grit_rs_core::app::App::default_path);

    match m.subcommand() {
        // pas de sous-commande -> plugin d'interface interactive
        None => Ok(ui.run(&path, lang.as_deref())?),
        Some((name, _)) => {
            let app = grit_rs_core::app::App::open(&path)?;
            for p in &cli_plugins {
                if p.commands().iter().any(|c| c.get_name() == name) {
                    return Ok(p.run(&app, &cmd, &m)?);
                }
            }
            anyhow::bail!("unknown subcommand: {name}")
        }
    }
}
