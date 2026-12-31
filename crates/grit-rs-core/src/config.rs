//! User configuration file (`~/.config/grit/config.toml`) for connection
//! parameters: `backend`, `db`, `readonly`.
//!
//! These live in a **separate config file**, not in the database `meta` table
//! (storing the DB path inside the DB itself would be circular). Priority:
//! CLI flags > environment (`GRIT_BACKEND` / `GRIT_DB` / `GRIT_READONLY`) >
//! config file > defaults.

use std::path::{Path, PathBuf};

/// Parsed config file (all keys optional; missing keys fall back to defaults).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Storage backend name ("sqlite", later "flat", "postgres", ...).
    pub backend: Option<String>,
    /// Database path (or URL for server backends).
    pub db: Option<PathBuf>,
    /// Open the store read-only.
    pub readonly: Option<bool>,
}

impl Config {
    /// Path of the config file: `$XDG_CONFIG_HOME/grit/config.toml`
    /// (i.e. `~/.config/grit/config.toml`).
    pub fn path() -> PathBuf {
        // test/override hook: GRIT_CONFIG points to an explicit config file
        if let Some(p) = std::env::var_os("GRIT_CONFIG")
            && !p.is_empty()
        {
            return PathBuf::from(p);
        }
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join("grit").join("config.toml");
        }
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("grit")
            .join("config.toml")
    }

    /// Load the config file; a missing file yields an empty config.
    pub fn load() -> Self {
        let Ok(text) = std::fs::read_to_string(Self::path()) else {
            return Self::default();
        };
        Self::parse(&text)
    }

    /// Minimal `key = value` parser (comments with `#`, strings in quotes).
    fn parse(text: &str) -> Self {
        let mut cfg = Config::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim().trim_matches('"');
            match k.trim() {
                "backend" => cfg.backend = Some(v.to_string()),
                "db" => cfg.db = Some(PathBuf::from(v)),
                "readonly" => cfg.readonly = v.parse::<bool>().ok(),
                _ => {}
            }
        }
        cfg
    }

    /// Persist the config back to the file.
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = String::from("# grit-rs configuration (connection parameters)\n");
        if let Some(b) = &self.backend {
            text.push_str(&format!("backend = \"{b}\"\n"));
        }
        if let Some(d) = &self.db {
            text.push_str(&format!("db = \"{}\"\n", d.display()));
        }
        if let Some(r) = self.readonly {
            text.push_str(&format!("readonly = {r}\n"));
        }
        write_private(&path, &text)
    }

    /// Set one key and persist.
    pub fn set_and_save(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        match key {
            "backend" => self.backend = Some(value.to_string()),
            "db" => self.db = Some(PathBuf::from(value)),
            "readonly" => self.readonly = value.parse::<bool>().ok(),
            _ => {}
        }
        self.save()
    }
}

/// Écrit le fichier de configuration avec des permissions restreintes : il
/// peut contenir une URL de connexion avec identifiants (`user:pass@host`).
/// Sur Unix, le fichier est créé en 0600 et ses permissions sont appliquées
/// **avant** toute truncation ou écriture ; sur les autres plateformes, simple
/// écriture.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        write_private_unix(path, text)
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, text)
    }
}

#[cfg(unix)]
fn write_private_unix(path: &Path, text: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    write_private_unix_with(path, text, |file| {
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
    })
}

#[cfg(unix)]
fn write_private_unix_with<F>(path: &Path, text: &str, restrict: F) -> std::io::Result<()>
where
    F: FnOnce(&std::fs::File) -> std::io::Result<()>,
{
    use std::io::{Seek, SeekFrom, Write};
    use std::os::unix::fs::OpenOptionsExt;

    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    // No truncate at open: if restricting an existing file fails, its old
    // contents and permissions are left untouched and no new secret is written.
    restrict(&file)?;
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(text.as_bytes())
}

/// Fully resolved backend configuration (CLI > env > config file > default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendConfig {
    /// Backend name ("sqlite").
    pub backend: String,
    /// Database path.
    pub db: PathBuf,
    /// Open read-only.
    pub readonly: bool,
}

impl BackendConfig {
    /// Resolve the effective configuration. `cli_*` are explicit CLI flags
    /// (highest priority), then `GRIT_*` env vars, then the config file.
    pub fn resolve(cli_backend: Option<&str>, cli_db: Option<PathBuf>, cli_readonly: bool) -> Self {
        let file = Config::load();
        let backend = cli_backend
            .map(str::to_string)
            .or_else(|| std::env::var("GRIT_BACKEND").ok())
            .or(file.backend)
            .unwrap_or_else(|| "sqlite".to_string());
        let db = cli_db
            .or_else(|| std::env::var_os("GRIT_DB").map(PathBuf::from))
            .or(file.db)
            .unwrap_or_else(crate::app::App::default_path);
        let readonly = if cli_readonly {
            true
        } else {
            std::env::var("GRIT_READONLY")
                .ok()
                .and_then(|v| v.parse::<bool>().ok())
                .or(file.readonly)
                .unwrap_or(false)
        };
        BackendConfig {
            backend,
            db,
            readonly,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parse_config() {
        let c =
            Config::parse("# comment\nbackend = \"flat\"\ndb = \"/tmp/x.db\"\nreadonly = true\n");
        assert_eq!(c.backend.as_deref(), Some("flat"));
        assert_eq!(c.db, Some(PathBuf::from("/tmp/x.db")));
        assert_eq!(c.readonly, Some(true));
        assert!(Config::parse("").backend.is_none());
    }

    #[test]
    fn write_private_restricts_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        write_private(&path, "db = \"/tmp/x.db\"\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "db = \"/tmp/x.db\"\n"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "config doit être en 0600, trouvé {mode:o}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn write_private_new_file_is_private_before_write() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        write_private_unix_with(&path, "secret\n", |file| {
            let mode = file.metadata()?.permissions().mode();
            assert_eq!(mode & 0o077, 0, "groupe/autres ont accès avant l'écriture");
            Ok(())
        })
        .unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "secret\n");
    }

    #[cfg(unix)]
    #[test]
    fn write_private_tightens_an_existing_loose_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "old = true\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&path, "new = true\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new = true\n");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn write_private_restriction_failure_preserves_old_contents() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "old = true\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let result = write_private_unix_with(&path, "new = true\n", |_| {
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "chmod injecté en échec",
            ))
        });
        assert_eq!(
            result.unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old = true\n");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "le fichier existant ne doit pas être tronqué");
    }
}
