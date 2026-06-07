//! Tauri commands for virtual host and SSL management.

use crate::AppState;
use larabud::{
    constants::LarabuDirs,
    ssl::{CertInfo, CertStore},
    vhosts::{
        generator::{VhostConfig, VhostGenerator, WebServer},
        hosts_file::HostsFile,
    },
};
use tauri::{AppHandle, Emitter, State};
use tracing::{error, info};

/// Generate vhost configs and /etc/hosts entry for a project.
///
/// 1. Renders nginx + apache vhost from templates.
/// 2. Writes both to the vhosts data dir.
/// 3. Adds domain to /etc/hosts (via pkexec).
#[tauri::command]
pub async fn generate_vhost(
    state: State<'_, AppState>,
    project: String,
) -> Result<(), String> {
    let dirs = dirs_from_state(&state)?;
    let tld = state.config.read().await.tld.clone();
    let server = state.config.read().await.web_server.clone();

    let cfg = VhostConfig::new(&project, &dirs, &tld);
    let templates_dir = std::path::Path::new("configs/templates");
    let gen = VhostGenerator::new(templates_dir, dirs.clone()).map_err(|e| e.to_string())?;

    gen.generate(&server, &cfg).map_err(|e| e.to_string())?;

    // Also generate for the other server so switching is instant
    let alt = if server == WebServer::Nginx {
        WebServer::Apache
    } else {
        WebServer::Nginx
    };
    let _ = gen.generate(&alt, &cfg);

    // Add /etc/hosts entry
    let hosts = HostsFile::read().await.map_err(|e| e.to_string())?;
    hosts
        .add_domain(&cfg.domain)
        .await
        .map_err(|e| e.to_string())?;

    info!(project, domain = %cfg.domain, "Vhost generated");
    Ok(())
}

/// Remove vhost configs and /etc/hosts entry for a project.
#[tauri::command]
pub async fn remove_vhost(
    state: State<'_, AppState>,
    project: String,
) -> Result<(), String> {
    let dirs = dirs_from_state(&state)?;
    let tld = state.config.read().await.tld.clone();
    let domain = format!("{project}.{tld}");
    let templates_dir = std::path::Path::new("configs/templates");

    let gen = VhostGenerator::new(templates_dir, dirs.clone()).map_err(|e| e.to_string())?;
    gen.remove(&WebServer::Nginx, &domain)
        .map_err(|e| e.to_string())?;
    gen.remove(&WebServer::Apache, &domain)
        .map_err(|e| e.to_string())?;

    let hosts = HostsFile::read().await.map_err(|e| e.to_string())?;
    hosts
        .remove_domain(&domain)
        .await
        .map_err(|e| e.to_string())?;

    info!(project, domain, "Vhost removed");
    Ok(())
}

/// Return SSL certificate info for a domain.
#[tauri::command]
pub async fn get_ssl_status(
    state: State<'_, AppState>,
    project: String,
) -> Result<CertInfo, String> {
    let dirs = dirs_from_state(&state)?;
    let tld = state.config.read().await.tld.clone();
    let domain = format!("{project}.{tld}");

    let store = CertStore::new(dirs);
    store.info(&domain).map_err(|e| e.to_string())
}

/// Regenerate (renew) the certificate for a domain.
#[tauri::command]
pub async fn renew_cert(
    app: AppHandle,
    state: State<'_, AppState>,
    project: String,
) -> Result<(), String> {
    let dirs = dirs_from_state(&state)?;
    let tld = state.config.read().await.tld.clone();
    let domain = format!("{project}.{tld}");

    let mkcert = larabud::ssl::Mkcert::new(&dirs);
    mkcert
        .renew_cert(&domain)
        .await
        .map_err(|e| e.to_string())?;

    // Emit so the UI refreshes the SSL badge
    let _ = app.emit("ssl://renewed", &domain);
    Ok(())
}

// ── Helper ────────────────────────────────────────────────────

fn dirs_from_state(state: &State<'_, AppState>) -> Result<LarabuDirs, String> {
    LarabuDirs::from_env().ok_or_else(|| "Cannot determine home directory".to_string())
}
