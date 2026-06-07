/**
 * projects.ts — Reactive store for the project list.
 *
 * Populated by the inotify watcher events from the Rust backend.
 */

import { writable } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import { getSslStatus, type Project, type CertInfo } from '$lib/api/projects';

// ─────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────

interface WatcherEvent {
  kind: 'created' | 'removed';
  name: string;
  path: string;
}

// ─────────────────────────────────────────────────────────────
// Store
// ─────────────────────────────────────────────────────────────

function createProjectsStore() {
  const { subscribe, set, update } = writable<Project[]>([]);

  async function init(tld: string): Promise<void> {
    // Listen for folder created/removed events from the Rust watcher
    await listen<WatcherEvent>('project://event', async ({ payload }) => {
      if (payload.kind === 'created') {
        // Fetch SSL info for the new project
        let ssl: CertInfo | null = null;
        try {
          ssl = await getSslStatus(payload.name);
        } catch {
          // no cert yet
        }

        update((projects) => {
          if (projects.some((p) => p.name === payload.name)) return projects;
          return [
            ...projects,
            {
              name: payload.name,
              domain: `${payload.name}.${tld}`,
              path: payload.path,
              ssl,
            },
          ];
        });
      } else {
        update((projects) => projects.filter((p) => p.name !== payload.name));
      }
    });

    // Refresh SSL status on cert renewal
    await listen<string>('ssl://renewed', async ({ payload: domain }) => {
      const project = domain.split('.')[0];
      let ssl: CertInfo | null = null;
      try {
        ssl = await getSslStatus(project);
      } catch {
        // ignore
      }
      update((projects) =>
        projects.map((p) => (p.name === project ? { ...p, ssl } : p))
      );
    });
  }

  return { subscribe, set, update, init };
}

export const projects = createProjectsStore();
