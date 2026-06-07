//! First-run setup Tauri commands.

use larabud::constants::LarabuDirs;
use serde::Serialize;
use tauri::State;
use tokio::process::Command;
use tracing::info;

#[derive(Debug, Serialize)]
pub struct DepCheck {
    pub name: String,
    pub present: bool,
    pub required: bool,
    pub install_hint: String,
}

/// Check all required and optional dependencies.
#[tauri::command]
pub async fn check_dependencies() -> Result<Vec<DepCheck>, String> {
    let mut checks = Vec::new();

    // Required
    checks.push(DepCheck {
        name: "systemctl (systemd)".to_string(),
        present: bin_exists("systemctl").await,
        required: true,
        install_hint: "Install systemd or run a systemd-enabled distro".to_string(),
    });

    checks.push(DepCheck {
        name: "pkexec (polkit)".to_string(),
        present: bin_exists("pkexec").await,
        required: true,
        install_hint: "sudo apt install policykit-1 | sudo dnf install polkit | sudo pacman -S polkit".to_string(),
    });

    // Optional but recommended
    checks.push(DepCheck {
        name: "mkcert".to_string(),
        present: mkcert_available().await,
        required: false,
        install_hint: "Will be auto-installed by Larabu on first use".to_string(),
    });

    checks.push(DepCheck {
        name: "Nginx".to_string(),
        present: bin_exists("nginx").await,
        required: false,
        install_hint: "sudo apt install nginx | sudo dnf install nginx | sudo pacman -S nginx".to_string(),
    });

    checks.push(DepCheck {
        name: "Apache2 / httpd".to_string(),
        present: bin_exists("apache2").await || bin_exists("httpd").await,
        required: false,
        install_hint: "sudo apt install apache2 | sudo dnf install httpd | sudo pacman -S apache".to_string(),
    });

    checks.push(DepCheck {
        name: "MySQL / MariaDB".to_string(),
        present: bin_exists("mysql").await || bin_exists("mariadb").await,
        required: false,
        install_hint: "sudo apt install mariadb-server | sudo dnf install mariadb | sudo pacman -S mariadb".to_string(),
    });

    checks.push(DepCheck {
        name: "PHP".to_string(),
        present: bin_exists("php").await,
        required: false,
        install_hint: "sudo apt install php | sudo dnf install php | sudo pacman -S php".to_string(),
    });

    checks.push(DepCheck {
        name: "Redis".to_string(),
        present: bin_exists("redis-server").await || bin_exists("redis").await,
        required: false,
        install_hint: "sudo apt install redis | sudo dnf install redis | sudo pacman -S redis".to_string(),
    });

    Ok(checks)
}

/// Install the mkcert local CA (requires polkit auth prompt).
#[tauri::command]
pub async fn install_mkcert_ca() -> Result<(), String> {
    let dirs = LarabuDirs::from_env()
        .ok_or_else(|| "Cannot determine home directory".to_string())?;
    let mkcert = larabud::ssl::Mkcert::new(&dirs);

    if !mkcert.is_available() {
        return Err("mkcert binary not found. Please restart Larabu to trigger auto-install.".to_string());
    }

    mkcert.install_ca().await.map_err(|e| e.to_string())
}

// ── Helpers ───────────────────────────────────────────────────

async fn bin_exists(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .await
        .map(|o| o.status.success())
        .unwrap_or(false)
}

async fn mkcert_available() -> bool {
    let dirs = LarabuDirs::from_env();
    match dirs {
        Some(d) => larabud::ssl::Mkcert::new(&d).is_available() || bin_exists("mkcert").await,
        None => bin_exists("mkcert").await,
    }
}
