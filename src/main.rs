use clap::Parser;
use grit_rs::cli::{run, Cli};

fn main() -> anyhow::Result<()> {
    run(Cli::parse())
}
