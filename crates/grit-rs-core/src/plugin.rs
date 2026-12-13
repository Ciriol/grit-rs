//! Contrat des plugins de grit-rs.
//!
//! Le binaire (`grit-rs`) est une simple racine de composition : il enregistre
//! les plugins fournis par les crates internes (CLI, TUI) et dispatch vers eux.
//! Les plugins ne dépendent que de [`crate::app::App`] (jamais l'inverse).
//! Registre statique (compilé dans le binaire) — pas de chargement dynamique.

use std::path::Path;

use clap::{ArgMatches, Command};

use crate::app::App;

/// Un plugin de commandes CLI : fournit des sous-commandes clap et les exécute
/// contre le core.
pub trait CliPlugin {
    /// Identifiant du plugin (pour le dispatch/debug).
    fn name(&self) -> &'static str;
    /// Sous-commandes clap fournies par ce plugin.
    fn commands(&self) -> Vec<Command>;
    /// Exécute la sous-commande demandée ; `matches` est le `ArgMatches`
    /// top-level (qui contient le sous-command), `root` la commande clap
    /// complète (utile pour `completions`).
    fn run(&self, app: &App, root: &Command, matches: &ArgMatches) -> anyhow::Result<()>;
}

/// Un plugin d'interface interactive (la TUI). Lancé quand aucun sous-command
/// n'est donné.
pub trait UiPlugin {
    /// Node name.
    fn name(&self) -> &'static str;
    /// Lance l'interface sur la base `db` (langue explicite éventuelle).
    fn run(&self, db: &Path, lang: Option<&str>) -> anyhow::Result<()>;
}
