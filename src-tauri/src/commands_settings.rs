//! Tauri commands for app settings and port monitoring.

use crate::{AppConfig, AppState};
use larabud::{constants::*, services::ServiceName};
use serde::{Deserialize, Serialize};
use tauri::State;

/// A snapshot of port usage for the main services.
#[derive(Debug, Serialize)]
pub struct PortUsage {
    pub port: u16,
    pub service: String,
    pub in_use: bool,
}

/// Return current app config.
#[tauri::command]
pub async fn get_app_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.read().await.clone())
}

/// Persist updated app config.
#[tauri::command]
pub async fn set_app_config(
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<(), String> {
    let mut cfg = state.config.write().await;
    *cfg = config;
    // TODO Phase 4+: persist to ~/.config/larabu/config.toml
    Ok(())
}

/// Check which well-known ports are currently in use.
#[tauri::command]
pub async fn get_port_usage() -> Result<Vec<PortUsage>, String> {
    let ports = vec![
        (DEFAULT_HTTP_PORT, "HTTP (Apache/Nginx)"),
        (DEFAULT_HTTPS_PORT, "HTTPS (Apache/Nginx)"),
        (DEFAULT_MYSQL_PORT, "MySQL/MariaDB"),
        (DEFAULT_REDIS_PORT, "Redis"),
        (DEFAULT_POSTGRESQL_PORT, "PostgreSQL"),
    ];

    let mut result = Vec::new();
    for (port, service) in ports {
        let in_use = is_port_in_use(port).await;
        result.push(PortUsage {
            port,
            service: service.to_string(),
            in_use,
        });
    }

    Ok(result)
}

async fn is_port_in_use(port: u16) -> bool {
    tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .is_err()
}
