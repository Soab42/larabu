//! inotify-based watcher for `~/larabu/www/`.
//!
//! Watches for top-level directory creation and removal inside the www
//! root and fires callbacks so the vhost generator can react in < 5 s.
//!
//! Uses the `notify` crate (cross-platform, inotify on Linux).

use crate::constants::LarabuDirs;
use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

// ──────────────────────────────────────────────────────────────
// Public types
// ──────────────────────────────────────────────────────────────

/// Events emitted by the project watcher.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProjectEvent {
    /// A new top-level directory was created in www root.
    Created { name: String, path: PathBuf },
    /// A top-level directory was removed from www root.
    Removed { name: String, path: PathBuf },
}

// ──────────────────────────────────────────────────────────────
// Watcher
// ──────────────────────────────────────────────────────────────

/// Starts watching the www root and sends `ProjectEvent`s over the
/// returned channel.  The watcher keeps running until the returned
/// `WatcherHandle` is dropped.
pub async fn watch_www_root(
    dirs: &LarabuDirs,
) -> Result<(mpsc::Receiver<ProjectEvent>, WatcherHandle)> {
    let www_root = dirs.www_root.clone();

    // Create the www root if it doesn't exist yet
    tokio::fs::create_dir_all(&www_root)
        .await
        .with_context(|| format!("Failed to create www root: {}", www_root.display()))?;

    info!(path = %www_root.display(), "Starting project watcher");

    let (tx, rx) = mpsc::channel::<ProjectEvent>(64);

    // `notify` uses a sync callback; bridge to async with a std channel
    let (inner_tx, inner_rx) = std::sync::mpsc::channel::<notify::Result<Event>>();

    let mut watcher = RecommendedWatcher::new(inner_tx, notify::Config::default())
        .context("Failed to create filesystem watcher")?;

    watcher
        .watch(&www_root, RecursiveMode::NonRecursive)
        .with_context(|| format!("Failed to watch {}", www_root.display()))?;

    // Spawn a blocking thread to drain the sync channel and convert events
    let www_root_clone = www_root.clone();
    let tx_clone = tx.clone();
    std::thread::spawn(move || {
        for result in inner_rx {
            match result {
                Ok(event) => {
                    if let Some(project_event) = classify_event(&event, &www_root_clone) {
                        debug!(event = ?project_event, "Project event");
                        let _ = tx_clone.blocking_send(project_event);
                    }
                }
                Err(e) => {
                    error!(error = %e, "Watcher error");
                }
            }
        }
    });

    Ok((rx, WatcherHandle { _watcher: watcher }))
}

/// RAII handle — drop to stop the watcher.
pub struct WatcherHandle {
    _watcher: RecommendedWatcher,
}

// ──────────────────────────────────────────────────────────────
// Private helpers
// ──────────────────────────────────────────────────────────────

/// Convert a raw notify event into a `ProjectEvent` if it's a
/// top-level directory create/remove in the www root.
fn classify_event(event: &Event, www_root: &Path) -> Option<ProjectEvent> {
    let path = event.paths.first()?;

    // Only care about direct children of www root (depth == 1)
    let parent = path.parent()?;
    if parent != www_root {
        return None;
    }

    // Only directories
    if !matches!(
        std::fs::metadata(path),
        Ok(m) if m.is_dir()
    ) && !matches!(event.kind, EventKind::Remove(_))
    {
        return None;
    }

    let name = path.file_name()?.to_string_lossy().to_string();

    // Skip hidden directories
    if name.starts_with('.') {
        return None;
    }

    match event.kind {
        EventKind::Create(_) => Some(ProjectEvent::Created {
            name,
            path: path.to_path_buf(),
        }),
        EventKind::Remove(_) => Some(ProjectEvent::Removed {
            name,
            path: path.to_path_buf(),
        }),
        _ => None,
    }
}

// ──────────────────────────────────────────────────────────────
// Tests
// ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use notify::{EventKind, event::CreateKind};
    use std::path::PathBuf;

    fn make_event(kind: EventKind, path: PathBuf) -> Event {
        Event {
            kind,
            paths: vec![path],
            attrs: Default::default(),
        }
    }

    #[test]
    fn hidden_dirs_ignored() {
        let www = PathBuf::from("/home/user/larabu/www");
        let event = make_event(
            EventKind::Create(CreateKind::Folder),
            www.join(".hidden"),
        );
        assert!(classify_event(&event, &www).is_none());
    }

    #[test]
    fn nested_paths_ignored() {
        let www = PathBuf::from("/home/user/larabu/www");
        let event = make_event(
            EventKind::Create(CreateKind::Folder),
            www.join("myapp/subdir"),
        );
        assert!(classify_event(&event, &www).is_none());
    }
}
