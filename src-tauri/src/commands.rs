//! Tauri command handlers.
//!
//! All commands return `Result<T, String>` so that errors serialise
//! cleanly to the frontend via `invoke()`.

use crate::AppState;
use larabud::services::{ServiceName, ServiceStatus};
use tauri::{AppHandle, Emitter, State};
use tracing::{error, info};

// ──────────────────────────────────────────────────────────────
// Event payload types
// ──────────────────────────────────────────────────────────────

/// Emitted whenever a service changes state.
#[derive(Clone, serde::Serialize)]
pub struct ServiceStatusEvent {
    pub service: String,
    pub status: ServiceStatus,
}

// ──────────────────────────────────────────────────────────────
// Commands
// ──────────────────────────────────────────────────────────────

/// Start a named service.
///
/// Emits a `service://status` event on the app window after the
/// operation completes (success *or* failure).
#[tauri::command]
pub async fn start_service(
    app: AppHandle,
    state: State<'_, AppState>,
    service: ServiceName,
) -> Result<(), String> {
    info!(service = %service, "start_service invoked");

    let registry = state.services.read().await;
    let controller = resolve_controller(&registry, &service)?;

    // Optimistically notify UI that we're starting
    emit_status(
        &app,
        service.to_string(),
        ServiceStatus::Starting,
    );

    match controller.start().await {
        Ok(()) => {
            info!(service = %service, "Service started successfully");
            emit_status(&app, service.to_string(), ServiceStatus::Running);
            Ok(())
        }
        Err(e) => {
            error!(service = %service, error = %e, "Failed to start service");
            emit_status(&app, service.to_string(), ServiceStatus::Failed);
            Err(e.to_string())
        }
    }
}

/// Stop a named service.
#[tauri::command]
pub async fn stop_service(
    app: AppHandle,
    state: State<'_, AppState>,
    service: ServiceName,
) -> Result<(), String> {
    info!(service = %service, "stop_service invoked");

    let registry = state.services.read().await;
    let controller = resolve_controller(&registry, &service)?;

    emit_status(&app, service.to_string(), ServiceStatus::Stopping);

    match controller.stop().await {
        Ok(()) => {
            info!(service = %service, "Service stopped");
            emit_status(&app, service.to_string(), ServiceStatus::Stopped);
            Ok(())
        }
        Err(e) => {
            error!(service = %service, error = %e, "Failed to stop service");
            emit_status(&app, service.to_string(), ServiceStatus::Failed);
            Err(e.to_string())
        }
    }
}

/// Query the current status of a named service.
#[tauri::command]
pub async fn get_service_status(
    state: State<'_, AppState>,
    service: ServiceName,
) -> Result<ServiceStatus, String> {
    let registry = state.services.read().await;
    let controller = resolve_controller(&registry, &service)?;

    controller
        .status()
        .await
        .map_err(|e| e.to_string())
}

// ──────────────────────────────────────────────────────────────
// Private helpers
// ──────────────────────────────────────────────────────────────

fn resolve_controller<'a>(
    registry: &'a crate::ServiceRegistry,
    service: &ServiceName,
) -> Result<&'a dyn larabud::services::ServiceController, String> {
    match service {
        ServiceName::Apache => Ok(registry.apache.as_ref()),
        ServiceName::Mysql => Ok(registry.mysql.as_ref()),
        ServiceName::Redis => Ok(registry.redis.as_ref()),
        ServiceName::Postgresql => Ok(registry.postgresql.as_ref()),
        _ => Err(format!("Service {:?} not yet implemented", service)),
    }
}

fn emit_status(app: &AppHandle, service: String, status: ServiceStatus) {
    let _ = app.emit("service://status", ServiceStatusEvent { service, status });
}
