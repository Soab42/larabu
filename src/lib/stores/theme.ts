/**
 * theme.ts — Dark / light theme toggle, persisted to localStorage.
 */

import { writable } from 'svelte/store';

export type Theme = 'dark' | 'light';

const STORAGE_KEY = 'larabu-theme';

function createThemeStore() {
  // Read persisted value or fall back to dark
  const initial: Theme =
    typeof localStorage !== 'undefined'
      ? (localStorage.getItem(STORAGE_KEY) as Theme) ?? 'dark'
      : 'dark';

  const { subscribe, set } = writable<Theme>(initial);

  function apply(theme: Theme) {
    document.documentElement.setAttribute('data-theme', theme);
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(STORAGE_KEY, theme);
    }
    set(theme);
  }

  function toggle() {
    let current: Theme = 'dark';
    subscribe((v) => { current = v; })();
    apply(current === 'dark' ? 'light' : 'dark');
  }

  // Apply on init
  if (typeof document !== 'undefined') {
    apply(initial);
  }

  return { subscribe, apply, toggle };
}

export const theme = createThemeStore();
