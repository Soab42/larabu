/**
 * settings.ts — Tauri invoke wrappers for app settings and port monitoring.
 */

import { invoke } from '@tauri-apps/api/core';

export interface AppConfig {
  tld: string;
  web_server: 'nginx' | 'apache';
  www_root: string;
}

export interface PortUsage {
  port: number;
  service: string;
  in_use: boolean;
}

export async function getAppConfig(): Promise<AppConfig> {
  return await invoke<AppConfig>('get_app_config');
}

export async function setAppConfig(config: AppConfig): Promise<void> {
  await invoke<void>('set_app_config', { config });
}

export async function getPortUsage(): Promise<PortUsage[]> {
  return await invoke<PortUsage[]>('get_port_usage');
}
