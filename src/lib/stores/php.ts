/**
 * php.ts — Reactive store for available PHP versions.
 */

import { writable } from 'svelte/store';
import { listPhpVersions, type PhpVersion } from '$lib/api/php';

function createPhpStore() {
  const { subscribe, set, update } = writable<PhpVersion[]>([]);

  async function refresh(): Promise<void> {
    try {
      const versions = await listPhpVersions();
      set(versions);
    } catch (err) {
      console.error('Failed to list PHP versions:', err);
      set([]);
    }
  }

  return { subscribe, set, update, refresh };
}

export const phpVersions = createPhpStore();
