/**
 * toast.ts — Application-wide notification store.
 */

import { writable } from 'svelte/store';

export type ToastVariant = 'success' | 'error' | 'warning' | 'info';

export interface Toast {
  id: string;
  message: string;
  variant: ToastVariant;
  duration: number; // ms; 0 = persist until dismissed
}

function createToastStore() {
  const { subscribe, update } = writable<Toast[]>([]);

  function push(message: string, variant: ToastVariant = 'info', duration = 4000): string {
    const id = crypto.randomUUID();
    const toast: Toast = { id, message, variant, duration };

    update((toasts) => [...toasts, toast]);

    if (duration > 0) {
      setTimeout(() => dismiss(id), duration);
    }

    return id;
  }

  function dismiss(id: string): void {
    update((toasts) => toasts.filter((t) => t.id !== id));
  }

  return {
    subscribe,
    success: (msg: string, duration?: number) => push(msg, 'success', duration),
    error: (msg: string, duration?: number) => push(msg, 'error', duration ?? 6000),
    warning: (msg: string, duration?: number) => push(msg, 'warning', duration),
    info: (msg: string, duration?: number) => push(msg, 'info', duration),
    dismiss,
  };
}

export const toast = createToastStore();
