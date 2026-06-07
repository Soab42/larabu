/**
 * services.ts — Tauri invoke wrappers for service control.
 *
 * All raw `invoke()` calls live here. Components must never call
 * `invoke()` directly — import from this module instead.
 */

import { invoke } from '@tauri-apps/api/core';

// ─────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────

export type ServiceName = 'apache' | 'nginx' | 'mysql' | 'redis' | 'postgresql';

export type ServiceStatus =
  | 'running'
  | 'stopped'
  | 'starting'
  | 'stopping'
  | 'failed'
  | 'unknown';

// ─────────────────────────────────────────────────────────────
// API calls
// ─────────────────────────────────────────────────────────────

/**
 * Start a named service.
 * Resolves when the start command is dispatched to systemd.
 * The actual status update arrives via the `service://status` event.
 */
export async function startService(service: ServiceName): Promise<void> {
  await invoke<void>('start_service', { service });
}

/**
 * Stop a named service gracefully.
 */
export async function stopService(service: ServiceName): Promise<void> {
  await invoke<void>('stop_service', { service });
}

/**
 * Query the current status of a service.
 * Use this for initial load; prefer the `service://status` event for
 * subsequent updates.
 */
export async function getServiceStatus(service: ServiceName): Promise<ServiceStatus> {
  return await invoke<ServiceStatus>('get_service_status', { service });
}
