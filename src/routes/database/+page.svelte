<script lang="ts">
  import { onMount } from 'svelte';
  import { services } from '$lib/stores/services';
  import DatabaseCard from '$lib/components/DatabaseCard.svelte';
  import PortMonitor from '$lib/components/PortMonitor.svelte';

  const DB_SERVICES = ['mysql', 'redis', 'postgresql'] as const;

  onMount(async () => {
    await services.init();
  });

  $: dbServices = [...$services.values()].filter(s =>
    (DB_SERVICES as readonly string[]).includes(s.name)
  );
</script>

<svelte:head>
  <title>Database — Larabu</title>
</svelte:head>

<div class="page">
  <header class="topbar">
    <h1 class="page-title">Database</h1>
    <p class="hint">
      Adminer auto-serves at
      <a href="https://adminer.test" target="_blank" rel="noreferrer">https://adminer.test</a>
      when MySQL is running.
    </p>
  </header>

  <div class="content">
    <div class="grid">
      {#each dbServices as svc (svc.name)}
        <DatabaseCard service={svc} />
      {/each}
    </div>

    <aside class="sidebar">
      <PortMonitor />
    </aside>
  </div>
</div>

<style>
  .page { display: flex; flex-direction: column; height: 100%; }

  .topbar {
    padding: var(--space-6) var(--space-8) var(--space-4);
    border-bottom: 1px solid var(--color-border);
    background: var(--color-bg);
    position: sticky;
    top: 0;
    z-index: 10;
  }

  .page-title { font-size: var(--font-size-xl); font-weight: 600; }
  .hint { font-size: var(--font-size-sm); color: var(--color-text-muted); margin-top: var(--space-1); }

  .content {
    flex: 1;
    overflow-y: auto;
    display: grid;
    grid-template-columns: 1fr 320px;
    gap: var(--space-8);
    padding: var(--space-8);
    align-items: start;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: var(--space-6);
  }
</style>
