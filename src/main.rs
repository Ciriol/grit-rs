use clap::Parser;
use grit_rs::cli::{run, Cli};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    grit_rs::i18n::init(cli.lang.as_deref());
    run(cli)
}
