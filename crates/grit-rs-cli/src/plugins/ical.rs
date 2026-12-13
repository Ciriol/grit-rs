//! Plugin CLI « ical » : interop iCalendar (RFC 5545), contre grit-rs-core.

use clap::{ArgMatches, Command, FromArgMatches, Subcommand};
use grit_rs_core::app::App;
use grit_rs_core::t;

use super::super::err_msg;
use grit_rs_core::plugin::{CliPlugin, PluginError};

#[derive(Subcommand)]
/// iCal subcommands.
pub enum IcalCmd {
    /// Import VTODO/VEVENT from an .ics file, a directory of .ics files
    /// (recursive), or stdin (-). Items are matched by UID: known UIDs are
    /// updated, unknown UIDs created; nothing is deleted.
    Import {
        /// .ics file, directory of .ics files, or - for stdin
        path: String,
    },
}

/// Plugin exposing the `ical` commands.
pub struct IcalCliPlugin;

impl CliPlugin for IcalCliPlugin {
    fn name(&self) -> &'static str {
        "cli-ical"
    }
    fn commands(&self) -> Vec<Command> {
        vec![
            Command::new("ical")
                .about("iCalendar (RFC 5545) interop")
                .subcommand_required(true)
                .subcommands(
                    IcalCmd::augment_subcommands(Command::new("ical"))
                        .get_subcommands()
                        .cloned()
                        .collect::<Vec<_>>(),
                ),
        ]
    }
    fn run(&self, app: &App, _root: &Command, matches: &ArgMatches) -> Result<(), PluginError> {
        let Some((_, sub)) = matches.subcommand() else {
            return Err(PluginError::Msg("ical: sous-commande requise".to_string()));
        };
        let cmd = IcalCmd::from_arg_matches(sub)?;
        match cmd {
            IcalCmd::Import { path } => {
                let summary = if path == "-" {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
                    let mut s = grit_rs_core::ical::ImportSummary::default();
                    grit_rs_core::ical::import_str(app, &buf, "<stdin>", &mut s);
                    s
                } else {
                    grit_rs_core::ical::import_path(app, std::path::Path::new(&path))
                        .map_err(|e| PluginError::Msg(err_msg(&e)))?
                };
                for w in &summary.warnings {
                    eprintln!("{}", t!("cli-warning", "msg" => w));
                }
                println!(
                    "{}",
                    t!(
                        "cli-ical-summary",
                        "created" => summary.created,
                        "updated" => summary.updated,
                        "unchanged" => summary.unchanged,
                        "skipped" => summary.skipped
                    )
                );
            }
        }
        Ok(())
    }
}
