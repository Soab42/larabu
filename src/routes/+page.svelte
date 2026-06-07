<script lang="ts">
  import { onMount } from 'svelte';
  import { services } from '$lib/stores/services';
  import ServiceCard from '$lib/components/ServiceCard.svelte';

  onMount(async () => {
    await services.init();
  });
</script>

<svelte:head>
  <title>Larabu</title>
</svelte:head>

<div class="shell">
  <!-- ── Sidebar ── -->
  <nav class="sidebar">
    <div class="logo">
      <span class="logo-icon">🐧</span>
      <span class="logo-text">Larabu</span>
    </div>

    <ul class="nav-list">
      <li class="nav-item active">
        <span class="nav-icon">⚡</span>
        Services
      </li>
      <li class="nav-item disabled" title="Coming in Phase 2">
        <span class="nav-icon">🌐</span>
        Projects
      </li>
      <li class="nav-item disabled" title="Coming in Phase 2">
        <span class="nav-icon">🔐</span>
        SSL
      </li>
      <li class="nav-item disabled" title="Coming in Phase 3">
        <span class="nav-icon">🐘</span>
        PHP
      </li>
      <li class="nav-item disabled" title="Coming in Phase 5">
        <span class="nav-icon">🗄️</span>
        Database
      </li>
    </ul>

    <div class="sidebar-footer">
      <span class="version">v0.1.0 · Phase 1</span>
    </div>
  </nav>

  <!-- ── Main content ── -->
  <main class="main">
    <header class="topbar">
      <h1 class="page-title">Services</h1>
    </header>

    <section class="service-grid">
      {#each [...$services.values()] as svc (svc.name)}
        <ServiceCard service={svc} />
      {/each}
    </section>
  </main>
</div>

<style>
  /* ── Shell layout ── */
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

  .logo-icon {
    font-size: 1.5rem;
  }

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
    cursor: pointer;
    color: var(--color-text-muted);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .nav-item.active {
    background: var(--color-primary-dim);
    color: var(--color-text);
  }

  .nav-item.disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .nav-item:not(.disabled):not(.active):hover {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .nav-icon {
    font-size: 1rem;
    width: 1.25rem;
    text-align: center;
  }

  .sidebar-footer {
    padding-top: var(--space-4);
    border-top: 1px solid var(--color-border);
  }

  .version {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  /* ── Main ── */
  .main {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }

  .topbar {
    padding: var(--space-6) var(--space-8);
    border-bottom: 1px solid var(--color-border);
    background: var(--color-bg);
    position: sticky;
    top: 0;
    z-index: 10;
  }

  .page-title {
    font-size: var(--font-size-xl);
    font-weight: 600;
  }

  /* ── Service grid ── */
  .service-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: var(--space-6);
    padding: var(--space-8);
  }
</style>
