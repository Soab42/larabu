//! Tauri commands for PTY (pseudo-terminal) management.
//!
//! Each `spawn_pty` call creates an isolated shell session.
//! Output is streamed back via `pty://output/<id>` events.
//! Uses the `portable-pty` crate for cross-platform PTY support.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use anyhow::{Context, Result};
use tauri::{AppHandle, Emitter, State};
use tracing::{error, info};

// We use a simple global registry keyed by UUID
type PtyRegistry = Arc<Mutex<HashMap<String, PtySession>>>;

struct PtySession {
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Box<dyn std::io::Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
}

// ── State ─────────────────────────────────────────────────────

pub struct PtyState {
    pub sessions: PtyRegistry,
}

impl PtyState {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

// ── Commands ──────────────────────────────────────────────────

/// Spawn a new PTY session and return its ID.
#[tauri::command]
pub async fn spawn_pty(
    app: AppHandle,
    pty_state: State<'_, PtyState>,
    cwd: String,
    env: HashMap<String, String>,
    cols: u16,
    rows: u16,
) -> Result<String, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let id_clone = id.clone();

    let sessions = Arc::clone(&pty_state.sessions);

    tokio::task::spawn_blocking(move || -> Result<()> {
        use portable_pty::{native_pty_system, CommandBuilder, PtySize};

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
            .context("Failed to open PTY")?;

        let mut cmd = CommandBuilder::new(std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string()));
        cmd.cwd(&cwd);
        for (k, v) in &env {
            cmd.env(k, v);
        }

        let child = pair.slave.spawn_command(cmd).context("Failed to spawn shell")?;
        let writer = pair.master.take_writer().context("Failed to get PTY writer")?;
        let mut reader = pair.master.try_clone_reader().context("Failed to get PTY reader")?;
        let master = pair.master;

        // Store session
        {
            let mut map = sessions.lock().unwrap();
            map.insert(id_clone.clone(), PtySession { master, writer, child });
        }

        // Stream output to frontend via events
        let app_clone = app.clone();
        let id_for_thread = id_clone.clone();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match std::io::Read::read(&mut reader, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let text = String::from_utf8_lossy(&buf[..n]).to_string();
                        let _ = app_clone.emit(&format!("pty://output/{id_for_thread}"), text);
                    }
                    Err(_) => break,
                }
            }
        });

        info!(id = %id_clone, cwd, "PTY spawned");
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;

    Ok(id)
}

/// Write data (keystrokes) to a PTY session.
#[tauri::command]
pub async fn write_pty(
    pty_state: State<'_, PtyState>,
    id: String,
    data: String,
) -> Result<(), String> {
    use std::io::Write;
    let mut sessions = pty_state.sessions.lock().unwrap();
    let session = sessions.get_mut(&id).ok_or_else(|| format!("PTY {id} not found"))?;
    session.writer.write_all(data.as_bytes()).map_err(|e| e.to_string())
}

/// Resize a PTY session.
#[tauri::command]
pub async fn resize_pty(
    pty_state: State<'_, PtyState>,
    id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    use portable_pty::PtySize;
    let sessions = pty_state.sessions.lock().unwrap();
    let session = sessions.get(&id).ok_or_else(|| format!("PTY {id} not found"))?;
    session
        .master
        .resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 })
        .map_err(|e| e.to_string())
}

/// Kill and clean up a PTY session.
#[tauri::command]
pub async fn kill_pty(
    pty_state: State<'_, PtyState>,
    id: String,
) -> Result<(), String> {
    let mut sessions = pty_state.sessions.lock().unwrap();
    if let Some(mut session) = sessions.remove(&id) {
        let _ = session.child.kill();
        info!(id, "PTY killed");
    }
    Ok(())
}

/// Return the www root path (used by the terminal for cwd).
#[tauri::command]
pub async fn get_www_root() -> Result<String, String> {
    let dirs = larabud::constants::LarabuDirs::from_env()
        .ok_or_else(|| "Cannot determine home directory".to_string())?;
    Ok(dirs.www_root.to_string_lossy().to_string())
}
