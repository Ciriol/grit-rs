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
            Arg::new("backend")
                .long("backend")
                .env("GRIT_BACKEND")
                .global(true)
                .help("Storage backend (default: sqlite; env GRIT_BACKEND, config ~/.config/grit/config.toml)"),
        )
        .arg(
            Arg::new("readonly")
                .long("readonly")
                .env("GRIT_READONLY")
                .global(true)
                .action(clap::ArgAction::SetTrue)
                .help("Open the database read-only (v1 files are read without migration; env GRIT_READONLY)"),
        )
        .arg(
            Arg::new("lang")
                .long("lang")
                .env("GRIT_LANG")
                .global(true)
                .help("UI language (available: en, fr, ja; default: en)"),
        );
    for p in &cli_plugins {
        for c in p.commands() {
            cmd = cmd.subcommand(c);
        }
    }

    let m = cmd.clone().get_matches();
    let lang = m.get_one::<String>("lang").cloned();
    grit_rs_core::i18n::init(lang.as_deref());
    let cfg = grit_rs_core::config::BackendConfig::resolve(
        m.get_one::<String>("backend").map(String::as_str),
        m.get_one::<PathBuf>("db").cloned(),
        m.get_flag("readonly"),
    );

    match m.subcommand() {
        // pas de sous-commande -> plugin d'interface interactive
        None => Ok(ui.run(&cfg, lang.as_deref())?),
        Some((name, _)) => {
            let app = grit_rs_core::app::App::open_backend(&cfg)?;
            for p in &cli_plugins {
                if p.commands().iter().any(|c| c.get_name() == name) {
                    return Ok(p.run(&app, &cmd, &m)?);
                }
            }
            anyhow::bail!("unknown subcommand: {name}")
        }
    }
}
