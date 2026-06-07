/**
 * database.ts — Database tool launcher helpers.
 */

import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-shell';

/** Open Adminer in the default browser. */
export async function openAdminer(): Promise<void> {
  await open('https://adminer.test');
}

/** Attempt to deep-link into TablePlus (macOS/Linux app). */
export async function openTablePlus(dbName?: string): Promise<void> {
  const url = dbName
    ? `tableplus://open?name=${encodeURIComponent(dbName)}`
    : 'tableplus://';
  await open(url);
}

/** Attempt to open DBeaver. */
export async function openDBeaver(): Promise<void> {
  await invoke<void>('open_dbeaver');
}
