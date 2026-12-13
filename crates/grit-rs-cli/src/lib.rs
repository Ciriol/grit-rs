//! grit-rs-cli — plugins de commandes CLI de grit-rs (contre grit-rs-core).
//!
//! Le binaire `grit-rs` est la racine de composition : il enregistre les
//! plugins CLI (ce crate + le plugin TUI de grit-rs-tui) et dispatch.

use std::io::IsTerminal;

pub mod plugins;

use grit_rs_core::app::{App, AppError, Resolved};
use grit_rs_core::model::NodeId;
use grit_rs_core::plugin::PluginError;

fn color_on() -> bool {
    std::io::stdout().is_terminal()
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn err_msg(e: &AppError) -> String {
    capitalize(&e.to_string())
}

fn view_root_id(app: &App, sel: &str) -> Result<NodeId, PluginError> {
    match app.resolve(sel)? {
        Resolved::Id(id) => Ok(id),
        Resolved::MockDate(_) => Ok(0),
    }
}
