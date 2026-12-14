//! Plugin TUI de grit-rs : interface interactive (UiPlugin) + commandes CLI
//! liées à la TUI (`tui`, `theme`, `dump-frame` caché).

use std::path::PathBuf;

use clap::{ArgMatches, Command, FromArgMatches, Subcommand};

use grit_rs_core::app::App;
use grit_rs_core::config::BackendConfig;
use grit_rs_core::plugin::{CliPlugin, PluginError, UiPlugin};
use grit_rs_core::t;

use crate::theme;

/// Plugin d'interface interactive : lancé quand aucun sous-command n'est donné.
pub struct TuiUiPlugin;

impl UiPlugin for TuiUiPlugin {
    fn name(&self) -> &'static str {
        "tui"
    }
    fn run(&self, cfg: &BackendConfig, lang: Option<&str>) -> Result<(), PluginError> {
        crate::run(cfg, lang)
    }
}

#[derive(Subcommand)]
enum TuiCmd {
    /// Launch the interactive TUI (default when no command is given)
    Tui,
    /// List TUI themes, or persist one as the TUI theme (env GRIT_THEME overrides at display)
    Theme { name: Option<String> },
    /// Hidden: print a demo dashboard frame as ANSI truecolor text (for docs/screenshots)
    #[command(hide = true)]
    DumpFrame,
}

/// Plugin CLI fourni par la TUI : `tui`, `theme`, `dump-frame`.
pub struct TuiCliPlugin;

impl CliPlugin for TuiCliPlugin {
    fn name(&self) -> &'static str {
        "tui"
    }
    fn commands(&self) -> Vec<Command> {
        TuiCmd::augment_subcommands(Command::new("grit-rs"))
            .get_subcommands()
            .cloned()
            .collect()
    }
    fn run(&self, app: &App, _root: &Command, matches: &ArgMatches) -> Result<(), PluginError> {
        match TuiCmd::from_arg_matches(matches)? {
            TuiCmd::Tui => {
                let cfg = BackendConfig::resolve(
                    matches.get_one::<String>("backend").map(String::as_str),
                    matches.get_one::<PathBuf>("db").cloned(),
                    matches.get_flag("readonly"),
                );
                let lang = matches.get_one::<String>("lang").cloned();
                TuiUiPlugin.run(&cfg, lang.as_deref())
            }
            TuiCmd::DumpFrame => {
                print!("{}", crate::dump_frame_ansi());
                Ok(())
            }
            TuiCmd::Theme { name } => {
                let names: Vec<&'static str> = theme::theme_names().collect();
                match name {
                    None => {
                        let current = theme::resolve(
                            std::env::var("GRIT_THEME").ok().as_deref(),
                            app.meta_get("theme").ok().flatten().as_deref(),
                        );
                        for n in &names {
                            if *n == current {
                                println!("{n} ({})", t!("cli-theme-current", "theme" => *n));
                            } else {
                                println!("{n}");
                            }
                        }
                    }
                    Some(n) => {
                        if theme::lookup(&n).is_none() {
                            return Err(PluginError::Msg(t!(
                                "cli-theme-unknown",
                                "name" => n.as_str(),
                                "list" => names.join(", ")
                            )));
                        }
                        app.meta_set("theme", &n)?;
                        println!("{}", t!("cli-theme-set", "theme" => n.as_str()));
                    }
                }

                Ok(())
            }
        }
    }
}
