//! Per-project `.larabu` configuration file (TOML format).

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Configuration stored in `<project>/.larabu`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProjectConfig {
    /// PHP version for this project, e.g. `"8.3"`.
    /// If `None`, the global default is used.
    pub php_version: Option<String>,
    /// Whether to enable HTTPS for this project.
    #[serde(default = "default_true")]
    pub ssl: bool,
    /// Custom domain override (defaults to `<name>.<global_tld>`).
    pub domain: Option<String>,
    /// Environment variables injected into the terminal and PHP-FPM.
    #[serde(default)]
    pub env: std::collections::HashMap<String, String>,
}

fn default_true() -> bool {
    true
}

impl ProjectConfig {
    /// Read from `<project_root>/.larabu`. Returns default if the file
    /// doesn't exist yet.
    pub fn read(project_root: &Path) -> Result<Self> {
        let path = project_root.join(".larabu");
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let config: Self = toml::from_str(&contents)
            .with_context(|| format!("Failed to parse {}", path.display()))?;
        Ok(config)
    }

    /// Write to `<project_root>/.larabu`.
    pub fn write(&self, project_root: &Path) -> Result<()> {
        let path = project_root.join(".larabu");
        let contents = toml::to_string_pretty(self)
            .context("Failed to serialise project config")?;
        std::fs::write(&path, contents)
            .with_context(|| format!("Failed to write {}", path.display()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn roundtrip() {
        let dir = TempDir::new().unwrap();
        let mut cfg = ProjectConfig::default();
        cfg.php_version = Some("8.3".to_string());
        cfg.env.insert("APP_ENV".to_string(), "local".to_string());

        cfg.write(dir.path()).unwrap();
        let loaded = ProjectConfig::read(dir.path()).unwrap();
        assert_eq!(loaded.php_version, Some("8.3".to_string()));
        assert_eq!(loaded.env.get("APP_ENV").unwrap(), "local");
    }

    #[test]
    fn defaults_when_missing() {
        let dir = TempDir::new().unwrap();
        let cfg = ProjectConfig::read(dir.path()).unwrap();
        assert!(cfg.php_version.is_none());
        assert!(cfg.ssl);
    }
}
