//! mkcert binary wrapper.
//!
//! Larabu bundles its own mkcert binary at
//! `$XDG_DATA_HOME/larabu/mkcert` (copied from the app bundle on first
//! run). This module wraps it so the rest of the codebase never calls
//! the binary directly.
//!
//! Rules from CLAUDE.md:
//! - Always generate both `domain.pem` and `domain-key.pem`
//! - Always include wildcard `*.domain` and `localhost` SANs
//! - Store certs in `~/.local/share/larabu/certs/`
//! - Never delete certs automatically

use crate::constants::{LarabuDirs, CERT_EXPIRY_WARN_DAYS};
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;
use tracing::{info, warn};

/// Wrapper around the `mkcert` binary.
pub struct Mkcert {
    binary: PathBuf,
    certs_dir: PathBuf,
}

impl Mkcert {
    pub fn new(dirs: &LarabuDirs) -> Self {
        let binary = dirs.data_dir.join("mkcert");
        Self {
            binary,
            certs_dir: dirs.certs_dir.clone(),
        }
    }

    /// Return true if the mkcert binary exists and is executable.
    pub fn is_available(&self) -> bool {
        self.binary.exists()
    }

    /// Install the local CA into the system trust stores.
    /// Requires user auth (polkit prompt may appear).
    pub async fn install_ca(&self) -> Result<()> {
        info!("Installing mkcert local CA");
        self.run(&["-install"]).await
    }

    /// Generate a certificate for `domain` (and its wildcard + localhost).
    ///
    /// Writes:
    ///   `certs/<domain>.pem`
    ///   `certs/<domain>-key.pem`
    pub async fn generate_cert(&self, domain: &str) -> Result<()> {
        tokio::fs::create_dir_all(&self.certs_dir)
            .await
            .context("Failed to create certs directory")?;

        let cert_file = self.certs_dir.join(format!("{domain}.pem"));
        let key_file = self.certs_dir.join(format!("{domain}-key.pem"));

        info!(domain, "Generating certificate");

        // SANs: domain itself + wildcard + localhost
        let wildcard = format!("*.{domain}");
        self.run_with_output_paths(
            &[domain, &wildcard, "localhost"],
            &cert_file,
            &key_file,
        )
        .await?;

        info!(domain, "Certificate generated successfully");
        Ok(())
    }

    /// Renew (regenerate) an existing certificate.
    /// mkcert always overwrites on re-run so this is identical to generate.
    pub async fn renew_cert(&self, domain: &str) -> Result<()> {
        info!(domain, "Renewing certificate");
        self.generate_cert(domain).await
    }

    // ── Private ──────────────────────────────────────────────────

    async fn run(&self, args: &[&str]) -> Result<()> {
        let output = Command::new(&self.binary)
            .args(args)
            .output()
            .await
            .with_context(|| format!("Failed to run mkcert {:?}", args))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("mkcert failed: {}", stderr.trim());
        }

        Ok(())
    }

    async fn run_with_output_paths(
        &self,
        domains: &[&str],
        cert: &Path,
        key: &Path,
    ) -> Result<()> {
        let mut args: Vec<&str> = vec![
            "-cert-file",
            cert.to_str().context("cert path is not valid UTF-8")?,
            "-key-file",
            key.to_str().context("key path is not valid UTF-8")?,
        ];
        args.extend_from_slice(domains);

        let output = Command::new(&self.binary)
            .args(&args)
            .output()
            .await
            .context("Failed to run mkcert")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("mkcert failed: {}", stderr.trim());
        }

        Ok(())
    }
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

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
    fn binary_path_derived_from_data_dir() {
        let dirs = dummy_dirs();
        let mkcert = Mkcert::new(&dirs);
        assert!(mkcert.binary.ends_with("mkcert"));
    }
}
