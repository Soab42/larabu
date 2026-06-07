//! Larabu Tauri application library.

use larabud::{
    distro::Distro,
    services::{ApacheService, MysqlService, PostgresqlService, RedisService, ServiceController},
    vhosts::generator::WebServer,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::RwLock;
use tracing::{error, info};

mod commands;
mod commands_php;
mod commands_pty;
mod commands_settings;
mod commands_setup;
mod commands_vhost;

pub use commands::*;
pub use commands_php::*;
pub use commands_pty::*;
pub use commands_settings::*;
pub use commands_setup::*;
pub use commands_vhost::*;

// ──────────────────────────────────────────────────────────────
// App config (persisted, runtime-mutable)
// ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub tld: String,
    pub web_server: WebServer,
    pub www_root: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tld: larabud::constants::DEFAULT_TLD.to_string(),
            web_server: WebServer::Nginx,
            www_root: "~/larabu/www".to_string(),
        }
    }
}

// ──────────────────────────────────────────────────────────────
// Shared application state
// ──────────────────────────────────────────────────────────────

pub struct ServiceRegistry {
    pub apache: Arc<dyn ServiceController>,
    pub mysql: Arc<dyn ServiceController>,
    pub redis: Arc<dyn ServiceController>,
    pub postgresql: Arc<dyn ServiceController>,
}

pub struct AppState {
    pub services: RwLock<ServiceRegistry>,
    pub config: RwLock<AppConfig>,
}

// ──────────────────────────────────────────────────────────────
// App entry point
// ──────────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "larabu=info".into()),
        )
        .init();

    info!("Larabu starting");

    let distro = Distro::detect().unwrap_or_else(|e| {
        error!("Distro detection failed: {e}. Defaulting to Ubuntu family.");
        Distro::Ubuntu
    });

    info!(distro = %distro, "Distro detected");

    let pty_state = commands_pty::PtyState::new();

    let state = AppState {
        services: RwLock::new(ServiceRegistry {
            apache: Arc::new(ApacheService::new(&distro)),
            mysql: Arc::new(MysqlService::new(&distro)),
            redis: Arc::new(RedisService::new(&distro)),
            postgresql: Arc::new(PostgresqlService::new(&distro)),
        }),
        config: RwLock::new(AppConfig::default()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(state)
        .manage(pty_state)
        .invoke_handler(tauri::generate_handler![
            commands::start_service,
            commands::stop_service,
            commands::get_service_status,
            commands_vhost::generate_vhost,
            commands_vhost::remove_vhost,
            commands_vhost::get_ssl_status,
            commands_vhost::renew_cert,
            commands_php::list_php_versions,
            commands_php::set_project_php,
            commands_php::install_php_version,
            commands_settings::get_app_config,
            commands_settings::set_app_config,
            commands_settings::get_port_usage,
            commands_pty::spawn_pty,
            commands_pty::write_pty,
            commands_pty::resize_pty,
            commands_pty::kill_pty,
            commands_pty::get_www_root,
            commands_setup::check_dependencies,
            commands_setup::install_mkcert_ca,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Larabu");
}
