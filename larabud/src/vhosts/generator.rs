//! Virtual host config generator using Tera templating.
//!
//! Renders either an Nginx or Apache SSL vhost from the bundled
//! templates and writes the result to the data dir.

use crate::constants::{LarabuDirs, DEFAULT_TLD};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tera::{Context as TeraCtx, Tera};
use tracing::{debug, info};

// ──────────────────────────────────────────────────────────────
// Types
// ──────────────────────────────────────────────────────────────

/// Which web server to generate a vhost for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WebServer {
    Nginx,
    Apache,
}

impl std::fmt::Display for WebServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WebServer::Nginx => write!(f, "nginx"),
            WebServer::Apache => write!(f, "apache"),
        }
    }
}

/// All variables needed to render a vhost template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VhostConfig {
    /// Project name, e.g. `myapp`
    pub project: String,
    /// Full domain, e.g. `myapp.test`
    pub domain: String,
    /// Absolute path to project root, e.g. `/home/user/larabu/www/myapp`
    pub root: PathBuf,
    /// Absolute path to TLS certificate
    pub cert_path: PathBuf,
    /// Absolute path to TLS key
    pub cert_key_path: PathBuf,
    /// PHP-FPM socket path (if PHP is enabled for this project)
    pub php_fpm_socket: Option<PathBuf>,
    /// PHP version string, e.g. `8.3`
    pub php_version: Option<String>,
    /// HTTP port (usually 80)
    pub http_port: u16,
    /// HTTPS port (usually 443)
    pub https_port: u16,
}

impl VhostConfig {
    pub fn new(project: &str, dirs: &LarabuDirs, tld: &str) -> Self {
        let domain = format!("{project}.{tld}");
        Self {
            project: project.to_string(),
            domain: domain.clone(),
            root: dirs.www_root.join(project),
            cert_path: dirs.cert_path(&domain),
            cert_key_path: dirs.cert_key_path(&domain),
            php_fpm_socket: None,
            php_version: None,
            http_port: crate::constants::DEFAULT_HTTP_PORT,
            https_port: crate::constants::DEFAULT_HTTPS_PORT,
        }
    }

    /// Set PHP-FPM socket for this vhost.
    pub fn with_php(mut self, version: &str, socket: PathBuf) -> Self {
        self.php_version = Some(version.to_string());
        self.php_fpm_socket = Some(socket);
        self
    }
}

// ──────────────────────────────────────────────────────────────
// Generator
// ──────────────────────────────────────────────────────────────

/// Renders and writes vhost configs from Tera templates.
pub struct VhostGenerator {
    tera: Tera,
    dirs: LarabuDirs,
}

impl VhostGenerator {
    /// Build a generator by loading templates from the given directory.
    pub fn new(templates_dir: &std::path::Path, dirs: LarabuDirs) -> Result<Self> {
        let pattern = templates_dir
            .join("**/*.tera")
            .to_string_lossy()
            .to_string();
        let tera = Tera::new(&pattern)
            .context("Failed to load Tera templates")?;
        Ok(Self { tera, dirs })
    }

    /// Render and write a vhost config file.
    ///
    /// Returns the path of the written file.
    pub fn generate(&self, server: &WebServer, cfg: &VhostConfig) -> Result<PathBuf> {
        let template_name = match server {
            WebServer::Nginx => "nginx-ssl.conf.tera",
            WebServer::Apache => "apache-ssl.conf.tera",
        };

        let mut ctx = TeraCtx::new();
        ctx.insert("project", &cfg.project);
        ctx.insert("domain", &cfg.domain);
        ctx.insert("root", &cfg.root.to_string_lossy().as_ref());
        ctx.insert("cert_path", &cfg.cert_path.to_string_lossy().as_ref());
        ctx.insert("cert_key_path", &cfg.cert_key_path.to_string_lossy().as_ref());
        ctx.insert("http_port", &cfg.http_port);
        ctx.insert("https_port", &cfg.https_port);

        if let Some(ref socket) = cfg.php_fpm_socket {
            ctx.insert("php_fpm_socket", &socket.to_string_lossy().as_ref());
        }
        if let Some(ref ver) = cfg.php_version {
            ctx.insert("php_version", ver);
        }

        let rendered = self
            .tera
            .render(template_name, &ctx)
            .with_context(|| format!("Failed to render template {template_name}"))?;

        // Write to vhosts dir: <server>/<domain>.conf
        let out_dir = self.dirs.vhosts_dir.join(server.to_string());
        std::fs::create_dir_all(&out_dir)?;
        let out_path = out_dir.join(format!("{}.conf", cfg.domain));

        std::fs::write(&out_path, rendered.as_bytes())
            .with_context(|| format!("Failed to write vhost to {}", out_path.display()))?;

        info!(
            server = %server,
            domain = %cfg.domain,
            path = %out_path.display(),
            "Vhost written"
        );

        Ok(out_path)
    }

    /// Remove a previously generated vhost config.
    pub fn remove(&self, server: &WebServer, domain: &str) -> Result<()> {
        let path = self
            .dirs
            .vhosts_dir
            .join(server.to_string())
            .join(format!("{domain}.conf"));

        if path.exists() {
            std::fs::remove_file(&path)
                .with_context(|| format!("Failed to remove {}", path.display()))?;
            info!(domain, "Vhost removed");
        } else {
            debug!(domain, "Vhost file not found — nothing to remove");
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

    #[test]
    fn vhost_config_derives_domain_correctly() {
        let dirs = LarabuDirs {
            config_dir: "/tmp/.config/larabu".into(),
            data_dir: "/tmp/.local/share/larabu".into(),
            www_root: "/tmp/larabu/www".into(),
            certs_dir: "/tmp/.local/share/larabu/certs".into(),
            shims_dir: "/tmp/.local/share/larabu/shims".into(),
            vhosts_dir: "/tmp/.local/share/larabu/vhosts".into(),
            logs_dir: "/tmp/.local/share/larabu/logs".into(),
        };
        let cfg = VhostConfig::new("myapp", &dirs, "test");
        assert_eq!(cfg.domain, "myapp.test");
        assert_eq!(cfg.root, std::path::Path::new("/tmp/larabu/www/myapp"));
    }
}
