/**
 * projects.ts — Tauri invoke wrappers for project and vhost management.
 */

import { invoke } from '@tauri-apps/api/core';

// ─────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────

export interface CertInfo {
  domain: string;
  cert_path: string;
  key_path: string;
  exists: boolean;
  days_until_expiry: number | null;
  expiring_soon: boolean;
}

export interface Project {
  name: string;
  domain: string;
  path: string;
  ssl: CertInfo | null;
}

// ─────────────────────────────────────────────────────────────
// API
// ─────────────────────────────────────────────────────────────

export async function generateVhost(project: string): Promise<void> {
  await invoke<void>('generate_vhost', { project });
}

export async function removeVhost(project: string): Promise<void> {
  await invoke<void>('remove_vhost', { project });
}

export async function getSslStatus(project: string): Promise<CertInfo> {
  return await invoke<CertInfo>('get_ssl_status', { project });
}

export async function renewCert(project: string): Promise<void> {
  await invoke<void>('renew_cert', { project });
}
