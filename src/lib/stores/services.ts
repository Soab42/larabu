/**
 * services.ts — Reactive store for service states.
 *
 * Initialises status for all known services on first import,
 * then stays live via the `service://status` Tauri event.
 */

import { writable, type Writable } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import { getServiceStatus, type ServiceName, type ServiceStatus } from '$lib/api/services';

// ─────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────

export interface ServiceState {
  name: ServiceName;
  label: string;
  status: ServiceStatus;
  /** Whether an action (start/stop) is currently in-flight. */
  loading: boolean;
}

export type ServicesMap = Map<ServiceName, ServiceState>;

// ─────────────────────────────────────────────────────────────
// Initial service definitions
// ─────────────────────────────────────────────────────────────

const SERVICE_DEFS: Array<{ name: ServiceName; label: string }> = [
  { name: 'apache',     label: 'Apache' },
  { name: 'mysql',      label: 'MySQL' },
  { name: 'redis',      label: 'Redis' },
  { name: 'postgresql', label: 'PostgreSQL' },
];

// ─────────────────────────────────────────────────────────────
// Store
// ─────────────────────────────────────────────────────────────

function createServicesStore(): Writable<ServicesMap> & { init: () => Promise<void> } {
  const initial: ServicesMap = new Map(
    SERVICE_DEFS.map(({ name, label }) => [
      name,
      { name, label, status: 'unknown', loading: false },
    ])
  );

  const { subscribe, set, update } = writable<ServicesMap>(initial);

  /** Fetch current status from the backend and start listening for events. */
  async function init(): Promise<void> {
    // Fetch initial statuses in parallel
    await Promise.allSettled(
      SERVICE_DEFS.map(async ({ name }) => {
        try {
          const status = await getServiceStatus(name);
          update((map) => {
            const entry = map.get(name);
            if (entry) map.set(name, { ...entry, status });
            return map;
          });
        } catch {
          // Status remains 'unknown' — not fatal
        }
      })
    );

    // Live event listener for status changes emitted by the Rust backend
    await listen<{ service: string; status: ServiceStatus }>(
      'service://status',
      ({ payload }) => {
        const name = payload.service as ServiceName;
        update((map) => {
          const entry = map.get(name);
          if (entry) {
            map.set(name, {
              ...entry,
              status: payload.status,
              loading: payload.status === 'starting' || payload.status === 'stopping',
            });
          }
          return map;
        });
      }
    );
  }

  return { subscribe, set, update, init };
}

export const services = createServicesStore();
