//! Contrat des plugins de grit-rs.
//!
//! Le binaire (`grit-rs`) est une simple racine de composition : il enregistre
//! les plugins fournis par les crates internes (CLI, TUI) et dispatch vers eux.
//! Les plugins ne dépendent que de [`crate::app::App`] (jamais l'inverse).
//! Registre statique (compilé dans le binaire) — pas de chargement dynamique.

use clap::{ArgMatches, Command};
use thiserror::Error;

use crate::app::App;
use crate::config::BackendConfig;

/// Erreur renvoyée par un plugin. Le binaire la convertit en `anyhow::Error`
/// à la frontière ; les libs restent en `thiserror`.
#[derive(Debug, Error)]
pub enum PluginError {
    /// Erreur de la couche application.
    #[error(transparent)]
    App(#[from] crate::app::AppError),
    /// Erreur de la couche stockage.
    #[error(transparent)]
    Store(#[from] crate::store::StoreError),
    /// Message ad hoc (i18n).
    #[error("{0}")]
    Msg(String),
    /// Erreur clap (parse des arguments).
    #[error(transparent)]
    Clap(#[from] clap::Error),
    /// Erreur I/O (lecture fichier/stdin).
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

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
    fn run(&self, app: &App, root: &Command, matches: &ArgMatches) -> Result<(), PluginError>;
}

/// Un plugin d'interface interactive (la TUI). Lancé quand aucun sous-command
/// n'est donné.
pub trait UiPlugin {
    /// Node name.
    fn name(&self) -> &'static str;
    /// Lance l'interface sur la base décrite par `cfg` (langue explicite éventuelle).
    fn run(&self, cfg: &BackendConfig, lang: Option<&str>) -> Result<(), PluginError>;
}
