//! PHP version detection, shim management, and distro-aware installation.
//!
//! The shim at `~/.local/share/larabu/shims/php` reads
//! `$LARABU_PHP_VERSION` (or the project's `.larabu` config) and
//! delegates to the correct PHP binary.

use crate::{constants::LarabuDirs, distro::Distro};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;
use tracing::{debug, info, warn};

// ──────────────────────────────────────────────────────────────
// Types
// ──────────────────────────────────────────────────────────────

/// A detected PHP installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhpVersion {
    /// e.g. `"8.3"`
    pub version: String,
    /// Absolute path to the php binary, e.g. `/usr/bin/php8.3`
    pub binary: PathBuf,
    /// PHP-FPM socket path for this version
    pub fpm_socket: PathBuf,
    /// PHP-FPM systemd unit name
    pub fpm_unit: String,
}

impl PhpVersion {
    /// Whether this version's FPM socket exists on disk (i.e. FPM is running).
    pub fn fpm_socket_exists(&self) -> bool {
        self.fpm_socket.exists()
    }
}

impl std::fmt::Display for PhpVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PHP {}", self.version)
    }
}

// ──────────────────────────────────────────────────────────────
// PhpSwitcher
// ──────────────────────────────────────────────────────────────

pub struct PhpSwitcher {
    dirs: LarabuDirs,
    distro: Distro,
}

impl PhpSwitcher {
    pub fn new(dirs: LarabuDirs, distro: Distro) -> Self {
        Self { dirs, distro }
    }

    /// Return all PHP versions detected on this system.
    pub async fn list_versions(&self) -> Result<Vec<PhpVersion>> {
        let mut versions = Vec::new();

        // Candidate version strings to probe
        let candidates = ["7.4", "8.0", "8.1", "8.2", "8.3", "8.4"];

        for ver in &candidates {
            if let Some(pv) = self.probe_version(ver).await {
                versions.push(pv);
            }
        }

        if versions.is_empty() {
            warn!("No PHP versions found on this system");
        }

        Ok(versions)
    }

    /// Install a PHP version using the distro package manager.
    pub async fn install_version(&self, version: &str) -> Result<()> {
        info!(version, distro = %self.distro, "Installing PHP");

        match &self.distro {
            Distro::Ubuntu => {
                // Assumes ondrej/php PPA is already added
                let pkg = format!("php{version} php{version}-fpm php{version}-cli php{version}-common");
                run_privileged(&["apt-get", "install", "-y", &pkg]).await
            }
            Distro::Fedora => {
                let pkg = format!("php{}", version.replace('.', ""));
                run_privileged(&["dnf", "install", "-y", &pkg]).await
            }
            Distro::Arch => {
                // Arch typically only ships one PHP version at a time in official repos
                run_privileged(&["pacman", "-S", "--noconfirm", "php", "php-fpm"]).await
            }
            Distro::Unknown(_) => {
                bail!("Cannot install PHP: unsupported distro");
            }
        }
    }

    /// Write the shim script to `~/.local/share/larabu/shims/php`.
    pub async fn install_shim(&self) -> Result<()> {
        tokio::fs::create_dir_all(&self.dirs.shims_dir)
            .await
            .context("Failed to create shims dir")?;

        let shim_path = self.dirs.shims_dir.join("php");
        let shim = include_str!("shim.sh");

        tokio::fs::write(&shim_path, shim)
            .await
            .context("Failed to write PHP shim")?;

        // Make executable
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(&shim_path, std::fs::Permissions::from_mode(0o755))
            .await
            .context("Failed to chmod PHP shim")?;

        info!(path = %shim_path.display(), "PHP shim installed");
        Ok(())
    }

    // ── Private ──────────────────────────────────────────────────

    /// Check if a given PHP version is installed; return its info if so.
    async fn probe_version(&self, ver: &str) -> Option<PhpVersion> {
        let binary = self.binary_path(ver);
        if !binary.exists() {
            debug!(ver, "PHP binary not found");
            return None;
        }

        let fpm_socket = self.fpm_socket_path(ver);
        let fpm_unit = self.fpm_unit_name(ver);

        debug!(ver, binary = %binary.display(), "Found PHP");

        Some(PhpVersion {
            version: ver.to_string(),
            binary,
            fpm_socket,
            fpm_unit,
        })
    }

    fn binary_path(&self, ver: &str) -> PathBuf {
        match &self.distro {
            Distro::Ubuntu => PathBuf::from(format!("/usr/bin/php{ver}")),
            Distro::Fedora => PathBuf::from(format!("/usr/bin/php")),
            Distro::Arch => PathBuf::from("/usr/bin/php"),
            Distro::Unknown(_) => PathBuf::from(format!("/usr/bin/php{ver}")),
        }
    }

    fn fpm_socket_path(&self, ver: &str) -> PathBuf {
        match &self.distro {
            Distro::Ubuntu => PathBuf::from(format!("/run/php/php{ver}-fpm.sock")),
            Distro::Fedora => PathBuf::from("/run/php-fpm/www.sock"),
            Distro::Arch => PathBuf::from("/run/php-fpm/php-fpm.sock"),
            Distro::Unknown(_) => PathBuf::from(format!("/run/php/php{ver}-fpm.sock")),
        }
    }

    fn fpm_unit_name(&self, ver: &str) -> String {
        match &self.distro {
            Distro::Ubuntu => format!("php{ver}-fpm"),
            Distro::Fedora => "php-fpm".to_string(),
            Distro::Arch => "php-fpm".to_string(),
            Distro::Unknown(_) => format!("php{ver}-fpm"),
        }
    }
}

// ──────────────────────────────────────────────────────────────
// Helpers
// ──────────────────────────────────────────────────────────────

async fn run_privileged(args: &[&str]) -> Result<()> {
    let output = Command::new("pkexec")
        .args(args)
        .output()
        .await
        .with_context(|| format!("Failed to spawn pkexec {:?}", args))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("pkexec {:?} failed: {}", args, stderr.trim());
    }
    Ok(())
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_dirs() -> LarabuDirs {
        LarabuDirs {
            config_dir: "/tmp/.config/larabu".into(),
            data_dir: "/tmp/.local/share/larabu".into(),
            www_root: "/tmp/larabu/www".into(),
            certs_dir: "/tmp/.local/share/larabu/certs".into(),
            shims_dir: "/tmp/.local/share/larabu/shims".into(),
            vhosts_dir: "/tmp/.local/share/larabu/vhosts".into(),
            logs_dir: "/tmp/.local/share/larabu/logs".into(),
        }
    }

    #[test]
    fn ubuntu_binary_path() {
        let switcher = PhpSwitcher::new(dummy_dirs(), Distro::Ubuntu);
        assert_eq!(
            switcher.binary_path("8.3"),
            PathBuf::from("/usr/bin/php8.3")
        );
    }

    #[test]
    fn ubuntu_socket_path() {
        let switcher = PhpSwitcher::new(dummy_dirs(), Distro::Ubuntu);
        assert_eq!(
            switcher.fpm_socket_path("8.3"),
            PathBuf::from("/run/php/php8.3-fpm.sock")
        );
    }
}
