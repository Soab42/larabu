//! Certificate path resolution and expiry checking.
//!
//! Reads X.509 cert metadata without shelling out — uses the `x509-parser`
//! crate for pure-Rust PEM parsing.

use crate::constants::{LarabuDirs, CERT_EXPIRY_WARN_DAYS};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::warn;

// ──────────────────────────────────────────────────────────────
// Types
// ──────────────────────────────────────────────────────────────

/// Metadata about a certificate on disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertInfo {
    pub domain: String,
    pub cert_path: PathBuf,
    pub key_path: PathBuf,
    /// Whether both cert and key files exist.
    pub exists: bool,
    /// Days until expiry (None if cert couldn't be parsed).
    pub days_until_expiry: Option<i64>,
    /// True if expiry is within the warn threshold.
    pub expiring_soon: bool,
}

// ──────────────────────────────────────────────────────────────
// CertStore
// ──────────────────────────────────────────────────────────────

/// Resolves cert paths and checks expiry for any domain.
pub struct CertStore {
    dirs: LarabuDirs,
}

impl CertStore {
    pub fn new(dirs: LarabuDirs) -> Self {
        Self { dirs }
    }

    /// Return cert info for a domain (paths + expiry).
    pub fn info(&self, domain: &str) -> Result<CertInfo> {
        let cert_path = self.dirs.cert_path(domain);
        let key_path = self.dirs.cert_key_path(domain);
        let exists = cert_path.exists() && key_path.exists();

        let (days_until_expiry, expiring_soon) = if exists {
            match self.days_until_expiry(&cert_path) {
                Ok(days) => {
                    let soon = days < CERT_EXPIRY_WARN_DAYS;
                    if soon {
                        warn!(domain, days, "Certificate expiring soon");
                    }
                    (Some(days), soon)
                }
                Err(e) => {
                    warn!(domain, error = %e, "Failed to parse cert expiry");
                    (None, false)
                }
            }
        } else {
            (None, false)
        };

        Ok(CertInfo {
            domain: domain.to_string(),
            cert_path,
            key_path,
            exists,
            days_until_expiry,
            expiring_soon,
        })
    }

    /// Check expiry for all domains that have certs in the certs dir.
    pub fn check_all(&self) -> Vec<CertInfo> {
        let Ok(entries) = std::fs::read_dir(&self.dirs.certs_dir) else {
            return vec![];
        };

        entries
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let name = entry.file_name();
                let name = name.to_string_lossy();

                // Only look at .pem files that don't end in -key.pem
                if name.ends_with(".pem") && !name.ends_with("-key.pem") {
                    let domain = name.trim_end_matches(".pem");
                    self.info(domain).ok()
                } else {
                    None
                }
            })
            .collect()
    }

    // ── Private ──────────────────────────────────────────────────

    /// Parse the PEM cert and return days remaining until expiry.
    fn days_until_expiry(&self, cert_path: &std::path::Path) -> Result<i64> {
        let pem = std::fs::read(cert_path)
            .with_context(|| format!("Failed to read {}", cert_path.display()))?;

        // Use x509-parser to extract the not-after field
        let (_, pem_data) = x509_parser::pem::parse_x509_pem(&pem)
            .map_err(|e| anyhow::anyhow!("PEM parse error: {:?}", e))?;
        let cert = pem_data
            .parse_x509()
            .map_err(|e| anyhow::anyhow!("X509 parse error: {:?}", e))?;

        let not_after = cert.validity().not_after.timestamp();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        Ok((not_after - now) / 86_400)
    }
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_cert_returns_exists_false() {
        let dirs = LarabuDirs {
            config_dir: "/nonexistent".into(),
            data_dir: "/nonexistent".into(),
            www_root: "/nonexistent".into(),
            certs_dir: "/nonexistent/certs".into(),
            shims_dir: "/nonexistent/shims".into(),
            vhosts_dir: "/nonexistent/vhosts".into(),
            logs_dir: "/nonexistent/logs".into(),
        };
        let store = CertStore::new(dirs);
        let info = store.info("myapp.test").unwrap();
        assert!(!info.exists);
        assert!(info.days_until_expiry.is_none());
    }
}
