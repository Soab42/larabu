//! Redis service controller.

use super::{ServiceController, ServiceName, ServiceStatus};
use crate::{constants::DEFAULT_REDIS_PORT, distro::Distro};
use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use tokio::process::Command;
use tokio::time::{sleep, Duration};
use tracing::{error, info, warn};

fn unit_name(distro: &Distro) -> &'static str {
    match distro {
        Distro::Ubuntu => "redis-server",
        Distro::Fedora => "redis",
        Distro::Arch => "redis",
        Distro::Unknown(_) => "redis",
    }
}

pub struct RedisService {
    unit: String,
}

impl RedisService {
    pub fn new(distro: &Distro) -> Self {
        Self { unit: unit_name(distro).to_string() }
    }
}

#[async_trait]
impl ServiceController for RedisService {
    fn name(&self) -> ServiceName {
        ServiceName::Redis
    }

    async fn start(&self) -> Result<()> {
        if port_in_use(DEFAULT_REDIS_PORT).await {
            bail!("Port {} already in use. Is Redis already running?", DEFAULT_REDIS_PORT);
        }
        info!(unit = %self.unit, "Starting Redis");
        systemctl_run(&["start", &self.unit]).await
    }

    async fn stop(&self) -> Result<()> {
        info!(unit = %self.unit, "Stopping Redis");
        let result = systemctl_run(&["stop", &self.unit]).await;
        if result.is_err() {
            sleep(Duration::from_secs(crate::constants::STOP_GRACE_PERIOD_SECS)).await;
            return result.context("Redis failed to stop");
        }
        Ok(())
    }

    async fn status(&self) -> Result<ServiceStatus> {
        let out = Command::new("systemctl")
            .args(["is-active", &self.unit])
            .output()
            .await
            .context("Failed to query Redis status")?;
        Ok(match out.stdout.as_slice().windows(6).next().map(|b| std::str::from_utf8(b).unwrap_or("")) {
            Some("active") => ServiceStatus::Running,
            _ => match String::from_utf8_lossy(&out.stdout).trim() {
                "active"       => ServiceStatus::Running,
                "activating"   => ServiceStatus::Starting,
                "deactivating" => ServiceStatus::Stopping,
                "inactive" | "failed" => ServiceStatus::Stopped,
                _ => ServiceStatus::Unknown,
            }
        })
    }

    async fn reload(&self) -> Result<()> {
        systemctl_run(&["restart", &self.unit]).await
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
    fn unit_per_distro() {
        assert_eq!(unit_name(&Distro::Ubuntu), "redis-server");
        assert_eq!(unit_name(&Distro::Arch), "redis");
    }
}
