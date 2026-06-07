//! All hardcoded paths and application defaults.
//!
//! Never use raw string literals for paths elsewhere in the codebase —
//! always reference a constant or the `LarabuDirs` helper here.

use std::path::PathBuf;

// ──────────────────────────────────────────────────────────────
// Application identity
// ──────────────────────────────────────────────────────────────

pub const APP_NAME: &str = "larabu";
pub const DAEMON_NAME: &str = "larabud";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ──────────────────────────────────────────────────────────────
// XDG / user-relative base directories
// These are resolved at runtime via `LarabuDirs`.
// The constants below are the *relative* segments appended to the
// appropriate XDG base (config, data, etc.).
// ──────────────────────────────────────────────────────────────

/// Relative path under `$XDG_CONFIG_HOME` (default `~/.config/`)
pub const CONFIG_DIR_NAME: &str = "larabu";

/// Relative path under `$XDG_DATA_HOME` (default `~/.local/share/`)
pub const DATA_DIR_NAME: &str = "larabu";

/// User project root (absolute, created on first run)
pub const WWW_ROOT_NAME: &str = "larabu/www";

// ──────────────────────────────────────────────────────────────
// Sub-directory names inside the data dir
// ──────────────────────────────────────────────────────────────

pub const CERTS_DIR_NAME: &str = "certs";
pub const SHIMS_DIR_NAME: &str = "shims";
pub const VHOSTS_DIR_NAME: &str = "vhosts";
pub const LOGS_DIR_NAME: &str = "logs";

// ──────────────────────────────────────────────────────────────
// Config file names
// ──────────────────────────────────────────────────────────────

pub const APP_CONFIG_FILE: &str = "config.toml";
pub const PROJECT_CONFIG_FILE: &str = ".larabu"; // per-project TOML

// ──────────────────────────────────────────────────────────────
// Networking defaults
// ──────────────────────────────────────────────────────────────

pub const DEFAULT_HTTP_PORT: u16 = 80;
pub const DEFAULT_HTTPS_PORT: u16 = 443;
pub const DEFAULT_MYSQL_PORT: u16 = 3306;
pub const DEFAULT_REDIS_PORT: u16 = 6379;
pub const DEFAULT_POSTGRESQL_PORT: u16 = 5432;

/// TLD used for local vhosts (e.g. `myapp.test`)
pub const DEFAULT_TLD: &str = "test";

// ──────────────────────────────────────────────────────────────
// SSL defaults
// ──────────────────────────────────────────────────────────────

/// Days remaining before a cert is considered "expiring soon"
pub const CERT_EXPIRY_WARN_DAYS: i64 = 30;

// ──────────────────────────────────────────────────────────────
// Service stop behaviour
// ──────────────────────────────────────────────────────────────

/// Seconds to wait for graceful SIGTERM before sending SIGKILL
pub const STOP_GRACE_PERIOD_SECS: u64 = 5;

// ──────────────────────────────────────────────────────────────
// Runtime path resolver
// ──────────────────────────────────────────────────────────────

/// Resolved absolute paths for the current user.
#[derive(Debug, Clone)]
pub struct LarabuDirs {
    /// `~/.config/larabu/`
    pub config_dir: PathBuf,
    /// `~/.local/share/larabu/`
    pub data_dir: PathBuf,
    /// `~/larabu/www/`
    pub www_root: PathBuf,
    /// `~/.local/share/larabu/certs/`
    pub certs_dir: PathBuf,
    /// `~/.local/share/larabu/shims/`
    pub shims_dir: PathBuf,
    /// `~/.local/share/larabu/vhosts/`
    pub vhosts_dir: PathBuf,
    /// `~/.local/share/larabu/logs/`
    pub logs_dir: PathBuf,
}

impl LarabuDirs {
    /// Build from the current user's home directory.
    ///
    /// Returns `None` if the home directory cannot be determined.
    pub fn from_env() -> Option<Self> {
        let home = dirs::home_dir()?;
        let config_dir = Self::xdg_config_home().unwrap_or_else(|| home.join(".config"))
            .join(CONFIG_DIR_NAME);
        let data_dir = Self::xdg_data_home().unwrap_or_else(|| home.join(".local/share"))
            .join(DATA_DIR_NAME);
        let www_root = home.join(WWW_ROOT_NAME);

        Some(Self {
            certs_dir: data_dir.join(CERTS_DIR_NAME),
            shims_dir: data_dir.join(SHIMS_DIR_NAME),
            vhosts_dir: data_dir.join(VHOSTS_DIR_NAME),
            logs_dir: data_dir.join(LOGS_DIR_NAME),
            config_dir,
            data_dir,
            www_root,
        })
    }

    fn xdg_config_home() -> Option<PathBuf> {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
    }

    fn xdg_data_home() -> Option<PathBuf> {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
    }

    /// Return the path to the main config file.
    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join(APP_CONFIG_FILE)
    }

    /// Return the cert path for a given domain (without extension).
    pub fn cert_path(&self, domain: &str) -> PathBuf {
        self.certs_dir.join(format!("{domain}.pem"))
    }

    /// Return the cert key path for a given domain.
    pub fn cert_key_path(&self, domain: &str) -> PathBuf {
        self.certs_dir.join(format!("{domain}-key.pem"))
    }
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cert_paths_have_correct_extensions() {
        let dirs = LarabuDirs {
            config_dir: PathBuf::from("/tmp/.config/larabu"),
            data_dir: PathBuf::from("/tmp/.local/share/larabu"),
            www_root: PathBuf::from("/tmp/larabu/www"),
            certs_dir: PathBuf::from("/tmp/.local/share/larabu/certs"),
            shims_dir: PathBuf::from("/tmp/.local/share/larabu/shims"),
            vhosts_dir: PathBuf::from("/tmp/.local/share/larabu/vhosts"),
            logs_dir: PathBuf::from("/tmp/.local/share/larabu/logs"),
        };

        assert!(dirs.cert_path("myapp").ends_with("myapp.pem"));
        assert!(dirs.cert_key_path("myapp").ends_with("myapp-key.pem"));
    }

    #[test]
    fn default_ports_are_sane() {
        assert_eq!(DEFAULT_HTTP_PORT, 80);
        assert_eq!(DEFAULT_HTTPS_PORT, 443);
        assert_eq!(DEFAULT_MYSQL_PORT, 3306);
    }
}
