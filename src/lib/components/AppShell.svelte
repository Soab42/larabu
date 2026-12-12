<script lang="ts">
  import type { Snippet } from 'svelte';
  import { page } from '$app/stores';
  import { theme } from '$lib/stores/theme';

  const NAV_ITEMS = [
    { href: '/',          icon: '⚡', label: 'Services' },
    { href: '/projects',  icon: '🌐', label: 'Projects' },
    { href: '/database',  icon: '🗄️', label: 'Database' },
    { href: '/terminal',  icon: '⌨️', label: 'Terminal' },
    { href: '/settings',  icon: '⚙️', label: 'Settings' },
  ];

  let { children }: { children: Snippet } = $props();
  let currentPath = $derived($page.url.pathname);
</script>

<div class="shell">
  <nav class="sidebar">
    <div class="logo">
      <span class="logo-icon">🐧</span>
      <span class="logo-text">Larabu</span>
    </div>

    <ul class="nav-list">
      {#each NAV_ITEMS as item}
        <li>
          <a
            class="nav-item"
            class:active={currentPath === item.href}
            href={item.href}
          >
            <span class="nav-icon">{item.icon}</span>
            {item.label}
          </a>
        </li>
      {/each}
    </ul>

    <div class="sidebar-footer">
      <button
        class="theme-toggle"
        onclick={() => theme.toggle()}
        title="Toggle theme"
      >
        {$theme === 'dark' ? '☀️' : '🌙'}
      </button>
      <span class="version">v0.1.0</span>
    </div>
  </nav>

  <main class="main">
    {@render children()}
  </main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
    overflow: hidden;
  }

  /* ── Sidebar ── */
  .sidebar {
    width: 220px;
    flex-shrink: 0;
    background: var(--color-surface);
    border-right: 1px solid var(--color-border);
    display: flex;
    flex-direction: column;
    padding: var(--space-4);
  }

  .logo {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-2) var(--space-6);
  }

  .logo-icon { font-size: 1.5rem; }

  .logo-text {
    font-size: var(--font-size-xl);
    font-weight: 700;
    background: linear-gradient(135deg, var(--color-primary), var(--color-info));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .nav-list {
    list-style: none;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 500;
    color: var(--color-text-muted);
    text-decoration: none;
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .nav-item.active {
    background: var(--color-primary-dim);
    color: var(--color-text);
  }

  .nav-item:not(.active):hover {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .nav-icon { width: 1.25rem; text-align: center; }

  .sidebar-footer {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-top: var(--space-4);
    border-top: 1px solid var(--color-border);
  }

  .theme-toggle {
    background: none;
    border: none;
    font-size: 1.1rem;
    cursor: pointer;
    padding: 2px;
    border-radius: var(--radius-sm);
  }

  .theme-toggle:hover { background: var(--color-surface-2); }

  .version {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    flex: 1;
    text-align: right;
  }

  /* ── Main ── */
  .main {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
</style>
