//! Apache HTTP Server service controller.
//!
//! Controls Apache via `systemctl --user` where possible,
//! falling back to the system unit (`apache2` / `httpd`).

use super::{ServiceController, ServiceName, ServiceStatus};
use crate::distro::Distro;
use anyhow::{Context, Result};
use async_trait::async_trait;
use tokio::process::Command;
use tokio::time::{sleep, Duration};
use tracing::{debug, error, info, warn};

/// The systemd unit name differs per distro.
fn unit_name(distro: &Distro) -> &'static str {
    match distro {
        Distro::Ubuntu => "apache2",
        Distro::Fedora => "httpd",
        Distro::Arch => "httpd",
        Distro::Unknown(_) => "apache2", // best-effort fallback
    }
}

/// Apache service controller.
pub struct ApacheService {
    unit: String,
}

impl ApacheService {
    pub fn new(distro: &Distro) -> Self {
        Self {
            unit: unit_name(distro).to_string(),
        }
    }
}

#[async_trait]
impl ServiceController for ApacheService {
    fn name(&self) -> ServiceName {
        ServiceName::Apache
    }

    async fn start(&self) -> Result<()> {
        info!(unit = %self.unit, "Starting Apache");
        systemctl_run(&["start", &self.unit]).await
    }

    async fn stop(&self) -> Result<()> {
        info!(unit = %self.unit, "Stopping Apache (graceful)");

        // Try graceful stop first
        let result = systemctl_run(&["stop", &self.unit]).await;

        if result.is_err() {
            warn!("Graceful stop failed — waiting grace period then forcing");
            sleep(Duration::from_secs(crate::constants::STOP_GRACE_PERIOD_SECS)).await;
            // systemctl stop already sends SIGTERM then SIGKILL, so this
            // should not reach here; log and propagate if it does.
            return result.context("Apache failed to stop");
        }

        Ok(())
    }

    async fn status(&self) -> Result<ServiceStatus> {
        let output = Command::new("systemctl")
            .args(["is-active", &self.unit])
            .output()
            .await
            .context("Failed to run systemctl is-active")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let state = stdout.trim();

        debug!(unit = %self.unit, state, "Apache status queried");

        Ok(match state {
            "active" => ServiceStatus::Running,
            "inactive" | "failed" => ServiceStatus::Stopped,
            "activating" => ServiceStatus::Starting,
            "deactivating" => ServiceStatus::Stopping,
            _ => ServiceStatus::Unknown,
        })
    }

    async fn reload(&self) -> Result<()> {
        info!(unit = %self.unit, "Reloading Apache config");
        systemctl_run(&["reload", &self.unit]).await
    }
}

// ──────────────────────────────────────────────────────────────
// Private helpers
// ──────────────────────────────────────────────────────────────

/// Run a `systemctl` subcommand and propagate stderr on failure.
async fn systemctl_run(args: &[&str]) -> Result<()> {
    let output = Command::new("systemctl")
        .args(args)
        .output()
        .await
        .with_context(|| format!("Failed to spawn systemctl {:?}", args))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        error!(args = ?args, stderr = %stderr, "systemctl command failed");
        anyhow::bail!("systemctl {:?} failed: {}", args, stderr.trim());
    }

    Ok(())
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_name_per_distro() {
        assert_eq!(unit_name(&Distro::Ubuntu), "apache2");
        assert_eq!(unit_name(&Distro::Fedora), "httpd");
        assert_eq!(unit_name(&Distro::Arch), "httpd");
    }

    #[test]
    fn service_name_is_apache() {
        let svc = ApacheService::new(&Distro::Ubuntu);
        assert_eq!(svc.name(), ServiceName::Apache);
    }
}
