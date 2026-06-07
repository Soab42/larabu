//! PostgreSQL service controller.

use super::{ServiceController, ServiceName, ServiceStatus};
use crate::{constants::DEFAULT_POSTGRESQL_PORT, distro::Distro};
use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use tokio::process::Command;
use tokio::time::{sleep, Duration};
use tracing::{error, info, warn};

fn unit_name(distro: &Distro) -> &'static str {
    match distro {
        // Ubuntu uses versioned units; fall back to `postgresql` as alias
        Distro::Ubuntu => "postgresql",
        Distro::Fedora => "postgresql",
        Distro::Arch => "postgresql",
        Distro::Unknown(_) => "postgresql",
    }
}

pub struct PostgresqlService {
    unit: String,
}

impl PostgresqlService {
    pub fn new(distro: &Distro) -> Self {
        Self { unit: unit_name(distro).to_string() }
    }
}

#[async_trait]
impl ServiceController for PostgresqlService {
    fn name(&self) -> ServiceName {
        ServiceName::Postgresql
    }

    async fn start(&self) -> Result<()> {
        if port_in_use(DEFAULT_POSTGRESQL_PORT).await {
            bail!("Port {} already in use. Is PostgreSQL already running?", DEFAULT_POSTGRESQL_PORT);
        }
        info!(unit = %self.unit, "Starting PostgreSQL");
        systemctl_run(&["start", &self.unit]).await
    }

    async fn stop(&self) -> Result<()> {
        info!(unit = %self.unit, "Stopping PostgreSQL");
        let result = systemctl_run(&["stop", &self.unit]).await;
        if result.is_err() {
            sleep(Duration::from_secs(crate::constants::STOP_GRACE_PERIOD_SECS)).await;
            return result.context("PostgreSQL failed to stop");
        }
        Ok(())
    }

    async fn status(&self) -> Result<ServiceStatus> {
        let out = Command::new("systemctl")
            .args(["is-active", &self.unit])
            .output()
            .await
            .context("Failed to query PostgreSQL status")?;
        Ok(match String::from_utf8_lossy(&out.stdout).trim() {
            "active"       => ServiceStatus::Running,
            "activating"   => ServiceStatus::Starting,
            "deactivating" => ServiceStatus::Stopping,
            "inactive" | "failed" => ServiceStatus::Stopped,
            _ => ServiceStatus::Unknown,
        })
    }

    async fn reload(&self) -> Result<()> {
        systemctl_run(&["reload", &self.unit]).await
    }
}

async fn systemctl_run(args: &[&str]) -> Result<()> {
    let out = Command::new("systemctl").args(args).output().await
        .with_context(|| format!("Failed to spawn systemctl {:?}", args))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        error!(args = ?args, stderr = %stderr, "systemctl failed");
        bail!("systemctl {:?} failed: {}", args, stderr.trim());
    }
    Ok(())
}

async fn port_in_use(port: u16) -> bool {
    tokio::net::TcpListener::bind(("127.0.0.1", port)).await.is_err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_name_is_postgresql() {
        let svc = PostgresqlService::new(&Distro::Ubuntu);
        assert_eq!(svc.name(), ServiceName::Postgresql);
    }
}
