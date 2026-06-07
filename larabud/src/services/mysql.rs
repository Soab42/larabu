//! MySQL / MariaDB service controller.
//!
//! On Ubuntu, MySQL and MariaDB both ship as `mysql` (or `mariadb`).
//! On Fedora the unit is `mysqld` or `mariadb`.
//! This module prefers MariaDB naming where both exist, matching
//! the typical Laragon-style setup.

use super::{ServiceController, ServiceName, ServiceStatus};
use crate::distro::Distro;
use anyhow::{Context, Result};
use async_trait::async_trait;
use tokio::process::Command;
use tokio::time::{sleep, Duration};
use tracing::{debug, error, info, warn};

fn unit_name(distro: &Distro) -> &'static str {
    match distro {
        Distro::Ubuntu => "mysql",   // covers mysql and mariadb on ubuntu
        Distro::Fedora => "mariadb", // Fedora ships mariadb by default
        Distro::Arch => "mariadb",
        Distro::Unknown(_) => "mysql",
    }
}

/// MySQL / MariaDB service controller.
pub struct MysqlService {
    unit: String,
}

impl MysqlService {
    pub fn new(distro: &Distro) -> Self {
        Self {
            unit: unit_name(distro).to_string(),
        }
    }
}

#[async_trait]
impl ServiceController for MysqlService {
    fn name(&self) -> ServiceName {
        ServiceName::Mysql
    }

    async fn start(&self) -> Result<()> {
        // Check that the default port isn't already in use before starting
        if port_in_use(crate::constants::DEFAULT_MYSQL_PORT).await {
            warn!(
                port = crate::constants::DEFAULT_MYSQL_PORT,
                "MySQL port is already in use — skipping start"
            );
            anyhow::bail!(
                "Port {} is already in use. Is MySQL already running?",
                crate::constants::DEFAULT_MYSQL_PORT
            );
        }

        info!(unit = %self.unit, "Starting MySQL/MariaDB");
        systemctl_run(&["start", &self.unit]).await
    }

    async fn stop(&self) -> Result<()> {
        info!(unit = %self.unit, "Stopping MySQL/MariaDB (graceful)");
        let result = systemctl_run(&["stop", &self.unit]).await;

        if result.is_err() {
            warn!("Graceful stop failed — waiting grace period");
            sleep(Duration::from_secs(crate::constants::STOP_GRACE_PERIOD_SECS)).await;
            return result.context("MySQL failed to stop");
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

        debug!(unit = %self.unit, state, "MySQL status queried");

        Ok(match state {
            "active" => ServiceStatus::Running,
            "inactive" | "failed" => ServiceStatus::Stopped,
            "activating" => ServiceStatus::Starting,
            "deactivating" => ServiceStatus::Stopping,
            _ => ServiceStatus::Unknown,
        })
    }

    async fn reload(&self) -> Result<()> {
        // MySQL doesn't support in-place config reload like Apache does;
        // a restart is required.
        info!(unit = %self.unit, "Restarting MySQL (reload requested)");
        systemctl_run(&["restart", &self.unit]).await
    }
}

// ──────────────────────────────────────────────────────────────
// Private helpers
// ──────────────────────────────────────────────────────────────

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

/// Check if a TCP port is already bound on localhost.
async fn port_in_use(port: u16) -> bool {
    tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .is_err()
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_name_per_distro() {
        assert_eq!(unit_name(&Distro::Ubuntu), "mysql");
        assert_eq!(unit_name(&Distro::Fedora), "mariadb");
        assert_eq!(unit_name(&Distro::Arch), "mariadb");
    }

    #[test]
    fn service_name_is_mysql() {
        let svc = MysqlService::new(&Distro::Ubuntu);
        assert_eq!(svc.name(), ServiceName::Mysql);
    }

    #[tokio::test]
    async fn port_not_in_use_on_unlikely_port() {
        // Port 19731 is extremely unlikely to be in use in CI
        assert!(!port_in_use(19731).await);
    }
}
