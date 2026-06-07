/**
 * php.ts — Tauri invoke wrappers for PHP version management.
 */

import { invoke } from '@tauri-apps/api/core';

export interface PhpVersion {
  version: string;
  binary: string;
  fpm_socket: string;
  fpm_unit: string;
}

export async function listPhpVersions(): Promise<PhpVersion[]> {
  return await invoke<PhpVersion[]>('list_php_versions');
}

export async function setProjectPhp(project: string, version: string): Promise<void> {
  await invoke<void>('set_project_php', { project, version });
}

export async function installPhpVersion(version: string): Promise<void> {
  await invoke<void>('install_php_version', { version });
}
