//! `/etc/hosts` manager — reads and writes via `pkexec` / polkit.
//!
//! **Never writes to `/etc/hosts` directly** — all mutations go through
//! a pkexec-wrapped helper script so no permanent root access is needed.

use anyhow::{bail, Context, Result};
use std::net::IpAddr;
use tokio::process::Command;
use tracing::{debug, info};

const HOSTS_PATH: &str = "/etc/hosts";
const LARABU_BEGIN: &str = "# BEGIN larabu";
const LARABU_END: &str = "# END larabu";
const LOCALHOST_IP: &str = "127.0.0.1";

/// Reads and manages the Larabu block inside `/etc/hosts`.
pub struct HostsFile {
    /// The full contents of /etc/hosts at time of read.
    raw: String,
}

impl HostsFile {
    /// Read the current contents of `/etc/hosts`.
    pub async fn read() -> Result<Self> {
        let raw = tokio::fs::read_to_string(HOSTS_PATH)
            .await
            .context("Failed to read /etc/hosts")?;
        Ok(Self { raw })
    }

    /// True if the domain already has an entry in the Larabu block.
    pub fn has_domain(&self, domain: &str) -> bool {
        self.larabu_entries().any(|(_, d)| d == domain)
    }

    /// Return all (ip, domain) pairs in the Larabu block.
    pub fn larabu_entries(&self) -> impl Iterator<Item = (&str, &str)> {
        let (_, block) = self.larabu_block();
        block.lines().filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let mut parts = line.split_whitespace();
            let ip = parts.next()?;
            let domain = parts.next()?;
            Some((ip, domain))
        })
    }

    /// Add a domain pointing to 127.0.0.1.
    /// Writes to disk via pkexec — will prompt for auth if needed.
    pub async fn add_domain(&self, domain: &str) -> Result<()> {
        if self.has_domain(domain) {
            debug!(domain, "Domain already in /etc/hosts");
            return Ok(());
        }

        let new_line = format!("{LOCALHOST_IP} {domain}");
        let new_contents = self.with_entry_added(&new_line);

        info!(domain, "Adding domain to /etc/hosts");
        write_hosts_via_pkexec(&new_contents).await
    }

    /// Remove a domain from the Larabu block.
    pub async fn remove_domain(&self, domain: &str) -> Result<()> {
        if !self.has_domain(domain) {
            debug!(domain, "Domain not in /etc/hosts — nothing to remove");
            return Ok(());
        }

        let new_contents = self.with_entry_removed(domain);
        info!(domain, "Removing domain from /etc/hosts");
        write_hosts_via_pkexec(&new_contents).await
    }

    // ── Private helpers ──────────────────────────────────────────

    /// Returns (prefix_before_block, block_contents, suffix_after_block).
    fn larabu_block(&self) -> (&str, &str) {
        let begin = self.raw.find(LARABU_BEGIN);
        let end = self.raw.find(LARABU_END);

        match (begin, end) {
            (Some(b), Some(e)) => {
                let start = b + LARABU_BEGIN.len();
                let block = self.raw[start..e].trim();
                (block, block)
            }
            _ => ("", ""),
        }
    }

    fn with_entry_added(&self, new_line: &str) -> String {
        if let (Some(begin), Some(end)) = (
            self.raw.find(LARABU_BEGIN),
            self.raw.find(LARABU_END),
        ) {
            let end_tag_start = end + LARABU_END.len();
            let before = &self.raw[..end];
            let after = &self.raw[end_tag_start..];
            format!("{before}\n{new_line}\n{LARABU_END}{after}")
        } else {
            // No block yet — append one
            format!(
                "{raw}\n{LARABU_BEGIN}\n{new_line}\n{LARABU_END}\n",
                raw = self.raw.trim_end()
            )
        }
    }

    fn with_entry_removed(&self, domain: &str) -> String {
        let lines: Vec<&str> = self
            .raw
            .lines()
            .filter(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                // Keep the line unless it's an entry for this domain
                !(parts.len() >= 2 && parts[1] == domain)
            })
            .collect();
        lines.join("\n") + "\n"
    }
}

/// Write new /etc/hosts contents using pkexec + tee.
///
/// We pipe the content through `pkexec tee /etc/hosts` so the polkit
/// auth dialog appears only for this one write operation.
async fn write_hosts_via_pkexec(contents: &str) -> Result<()> {
    use tokio::io::AsyncWriteExt;
    use tokio::process::Command;

    let mut child = Command::new("pkexec")
        .args(["tee", HOSTS_PATH])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .context("Failed to spawn pkexec — is polkit installed?")?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(contents.as_bytes())
            .await
            .context("Failed to write to pkexec stdin")?;
    }

    let output = child.wait_with_output().await?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("pkexec tee failed: {}", stderr.trim());
    }

    Ok(())
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts_with_block(entries: &[&str]) -> HostsFile {
        let block = entries.join("\n");
        let raw = format!(
            "127.0.0.1 localhost\n\n{LARABU_BEGIN}\n{block}\n{LARABU_END}\n"
        );
        HostsFile { raw }
    }

    #[test]
    fn detects_existing_domain() {
        let hf = hosts_with_block(&["127.0.0.1 myapp.test"]);
        assert!(hf.has_domain("myapp.test"));
        assert!(!hf.has_domain("other.test"));
    }

    #[test]
    fn adds_entry_to_block() {
        let hf = hosts_with_block(&["127.0.0.1 existing.test"]);
        let new = hf.with_entry_added("127.0.0.1 newapp.test");
        assert!(new.contains("newapp.test"));
        assert!(new.contains("existing.test"));
    }

    #[test]
    fn removes_entry_from_block() {
        let hf = hosts_with_block(&["127.0.0.1 todelete.test", "127.0.0.1 keep.test"]);
        let new = hf.with_entry_removed("todelete.test");
        assert!(!new.contains("todelete.test"));
        assert!(new.contains("keep.test"));
    }

    #[test]
    fn creates_block_when_missing() {
        let hf = HostsFile {
            raw: "127.0.0.1 localhost\n".to_string(),
        };
        let new = hf.with_entry_added("127.0.0.1 myapp.test");
        assert!(new.contains(LARABU_BEGIN));
        assert!(new.contains(LARABU_END));
        assert!(new.contains("myapp.test"));
    }
}
