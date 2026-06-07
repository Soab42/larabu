//! Tauri commands for PHP version management.

use crate::AppState;
use larabud::{
    constants::LarabuDirs,
    distro::Distro,
    php::{project_config::ProjectConfig, switcher::PhpSwitcher, PhpVersion},
};
use tauri::State;
use tracing::info;

/// List all PHP versions currently installed on the system.
#[tauri::command]
pub async fn list_php_versions(
    state: State<'_, AppState>,
) -> Result<Vec<PhpVersion>, String> {
    let dirs = dirs()?;
    let distro = Distro::detect().map_err(|e| e.to_string())?;
    let switcher = PhpSwitcher::new(dirs, distro);
    switcher.list_versions().await.map_err(|e| e.to_string())
}

/// Set the PHP version for a specific project.
///
/// Writes to `<www_root>/<project>/.larabu` and regenerates the vhost.
#[tauri::command]
pub async fn set_project_php(
    state: State<'_, AppState>,
    project: String,
    version: String,
) -> Result<(), String> {
    let dirs = dirs()?;
    let www_root = dirs.www_root.clone();
    let project_root = www_root.join(&project);

    let mut cfg = ProjectConfig::read(&project_root).map_err(|e| e.to_string())?;
    cfg.php_version = Some(version.clone());
    cfg.write(&project_root).map_err(|e| e.to_string())?;

    info!(project, version, "PHP version set");
    Ok(())
}

/// Install a PHP version using the system package manager.
#[tauri::command]
pub async fn install_php_version(
    state: State<'_, AppState>,
    version: String,
) -> Result<(), String> {
    let dirs = dirs()?;
    let distro = Distro::detect().map_err(|e| e.to_string())?;
    let switcher = PhpSwitcher::new(dirs, distro);

    switcher
        .install_version(&version)
        .await
        .map_err(|e| e.to_string())
}

fn dirs() -> Result<LarabuDirs, String> {
    LarabuDirs::from_env().ok_or_else(|| "Cannot determine home directory".to_string())
}
