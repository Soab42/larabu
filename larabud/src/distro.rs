//! Linux distribution detection.
//!
//! Reads `/etc/os-release` (the standard file on all modern distros) and
//! maps the `ID` / `ID_LIKE` fields to one of the three supported families.
//! Always call this before any package-manager interaction.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;
use tracing::{debug, warn};

/// Supported distribution families.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Distro {
    /// Ubuntu, Pop!_OS, Linux Mint, etc.
    Ubuntu,
    /// Fedora, RHEL, CentOS Stream, etc.
    Fedora,
    /// Arch Linux, Manjaro, EndeavourOS, etc.
    Arch,
    /// Anything else — user will be prompted to install deps manually.
    Unknown(String),
}

impl Distro {
    /// Detect the running distro by parsing `/etc/os-release`.
    pub fn detect() -> Result<Self> {
        Self::detect_from_path("/etc/os-release")
    }

    /// Same as `detect()` but accepts a custom path — useful for tests.
    pub fn detect_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path.display()))?;

        let fields = parse_os_release(&contents);

        let id = fields.get("ID").map(|s| s.as_str()).unwrap_or("");
        let id_like = fields.get("ID_LIKE").map(|s| s.as_str()).unwrap_or("");

        debug!(id, id_like, "Parsed /etc/os-release");

        let distro = detect_from_fields(id, id_like);
        Ok(distro)
    }

    /// Return the primary package manager for this distro.
    pub fn package_manager(&self) -> &'static str {
        match self {
            Distro::Ubuntu => "apt",
            Distro::Fedora => "dnf",
            Distro::Arch => "pacman",
            Distro::Unknown(_) => "unknown",
        }
    }

    /// Return a human-readable name.
    pub fn display_name(&self) -> String {
        match self {
            Distro::Ubuntu => "Ubuntu/Debian".to_string(),
            Distro::Fedora => "Fedora/RHEL".to_string(),
            Distro::Arch => "Arch Linux".to_string(),
            Distro::Unknown(id) => format!("Unknown ({})", id),
        }
    }

    /// Return true if this distro is fully supported.
    pub fn is_supported(&self) -> bool {
        !matches!(self, Distro::Unknown(_))
    }
}

impl std::fmt::Display for Distro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

// ──────────────────────────────────────────────────────────────
// Private helpers
// ──────────────────────────────────────────────────────────────

/// Parse key=value (or key="value") lines from an os-release file.
fn parse_os_release(contents: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();

    for line in contents.lines() {
        let line = line.trim();

        // Skip comments and empty lines
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            // Strip surrounding quotes if present
            let value = value.trim_matches('"').trim_matches('\'');
            map.insert(key.to_string(), value.to_string());
        }
    }

    map
}

fn detect_from_fields(id: &str, id_like: &str) -> Distro {
    // Check ubuntu family
    if matches_any(id, &["ubuntu", "debian", "pop", "linuxmint", "elementary", "zorin"])
        || matches_any(id_like, &["ubuntu", "debian"])
    {
        return Distro::Ubuntu;
    }

    // Check fedora family
    if matches_any(id, &["fedora", "rhel", "centos", "rocky", "alma", "nobara"])
        || matches_any(id_like, &["fedora", "rhel"])
    {
        return Distro::Fedora;
    }

    // Check arch family
    if matches_any(id, &["arch", "manjaro", "endeavouros", "garuda", "artix"])
        || matches_any(id_like, &["arch"])
    {
        return Distro::Arch;
    }

    warn!(id, id_like, "Unrecognised distro");
    Distro::Unknown(id.to_string())
}

/// True if `haystack` matches any of the patterns (case-insensitive, word-boundary match).
fn matches_any(haystack: &str, patterns: &[&str]) -> bool {
    let lower = haystack.to_lowercase();
    patterns.iter().any(|p| {
        // Word-boundary: match whole word in space-separated ID_LIKE fields
        lower.split_whitespace().any(|word| word == *p) || lower == *p
    })
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn detect_from_str(contents: &str) -> Distro {
        let mut f = NamedTempFile::new().unwrap();
        write!(f, "{}", contents).unwrap();
        Distro::detect_from_path(f.path()).unwrap()
    }

    #[test]
    fn detects_ubuntu() {
        let distro = detect_from_str(
            r#"ID=ubuntu
ID_LIKE=debian
"#,
        );
        assert_eq!(distro, Distro::Ubuntu);
    }

    #[test]
    fn detects_pop_os() {
        let distro = detect_from_str(
            r#"ID=pop
ID_LIKE="ubuntu debian"
"#,
        );
        assert_eq!(distro, Distro::Ubuntu);
    }

    #[test]
    fn detects_fedora() {
        let distro = detect_from_str("ID=fedora\n");
        assert_eq!(distro, Distro::Fedora);
    }

    #[test]
    fn detects_arch() {
        let distro = detect_from_str("ID=arch\n");
        assert_eq!(distro, Distro::Arch);
    }

    #[test]
    fn detects_manjaro_via_id_like() {
        let distro = detect_from_str("ID=manjaro\nID_LIKE=arch\n");
        assert_eq!(distro, Distro::Arch);
    }

    #[test]
    fn unknown_distro_captured() {
        let distro = detect_from_str("ID=gentoo\n");
        assert!(matches!(distro, Distro::Unknown(_)));
        assert!(!distro.is_supported());
    }

    #[test]
    fn package_managers_correct() {
        assert_eq!(Distro::Ubuntu.package_manager(), "apt");
        assert_eq!(Distro::Fedora.package_manager(), "dnf");
        assert_eq!(Distro::Arch.package_manager(), "pacman");
    }
}
