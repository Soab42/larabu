<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { getPortUsage, type PortUsage } from '$lib/api/settings';

  let ports: PortUsage[] = [];
  let loading = true;
  let interval: ReturnType<typeof setInterval>;

  async function refresh() {
    try {
      ports = await getPortUsage();
    } catch (err) {
      console.error('Port monitor error:', err);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    refresh();
    interval = setInterval(refresh, 5000); // poll every 5 s
  });

  onDestroy(() => clearInterval(interval));
</script>

<div class="port-monitor">
  <h3 class="title">Port Monitor</h3>

  {#if loading}
    <p class="muted">Checking ports…</p>
  {:else}
    <ul class="port-list">
      {#each ports as p (p.port)}
        <li class="port-row">
          <span class="dot" class:in-use={p.in_use} class:free={!p.in_use}></span>
          <span class="port-num">{p.port}</span>
          <span class="service-label">{p.service}</span>
          <span class="status-label" class:used={p.in_use} class:open={!p.in_use}>
            {p.in_use ? 'In use' : 'Free'}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .port-monitor {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-lg);
    padding: var(--space-6);
  }

  .title {
    font-size: var(--font-size-md);
    font-weight: 600;
    margin-bottom: var(--space-4);
  }

  .muted {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .port-list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .port-row {
    display: grid;
    grid-template-columns: 12px 56px 1fr auto;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--color-border);
  }

  .port-row:last-child {
    border-bottom: none;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  .dot.in-use { background: var(--color-success); }
  .dot.free   { background: var(--color-border); }

  .port-num {
    font-family: var(--font-mono);
    font-size: var(--font-size-sm);
    font-weight: 600;
  }

  .service-label {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .status-label {
    font-size: var(--font-size-xs);
    font-weight: 500;
    padding: 2px 8px;
    border-radius: var(--radius-sm);
  }

  .status-label.used {
    background: color-mix(in srgb, var(--color-success) 12%, transparent);
    color: var(--color-success);
  }

  .status-label.open {
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }
</style>
