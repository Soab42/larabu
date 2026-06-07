<script lang="ts">
  import type { ServiceState } from '$lib/stores/services';
  import { startService, stopService } from '$lib/api/services';

  export let service: ServiceState;

  // ── Derived helpers ──────────────────────────────────────────

  $: isRunning  = service.status === 'running';
  $: isTransitioning = service.status === 'starting' || service.status === 'stopping';
  $: canStart   = !isRunning && !isTransitioning;
  $: canStop    = isRunning && !isTransitioning;
  $: statusLabel = service.status.charAt(0).toUpperCase() + service.status.slice(1);

  // ── Actions ──────────────────────────────────────────────────

  async function handleStart() {
    if (!canStart) return;
    try {
      await startService(service.name);
    } catch (err) {
      console.error(`Failed to start ${service.name}:`, err);
    }
  }

  async function handleStop() {
    if (!canStop) return;
    try {
      await stopService(service.name);
    } catch (err) {
      console.error(`Failed to stop ${service.name}:`, err);
    }
  }
</script>

<div class="card" class:running={isRunning} class:stopped={!isRunning && !isTransitioning} class:transitioning={isTransitioning}>
  <div class="card-header">
    <span class="status-dot" aria-hidden="true"></span>
    <h2 class="service-name">{service.label}</h2>
    <span class="status-badge">{statusLabel}</span>
  </div>

  <div class="card-actions">
    <button
      class="btn btn-start"
      disabled={!canStart}
      on:click={handleStart}
      aria-label="Start {service.label}"
    >
      {#if service.status === 'starting'}
        Starting…
      {:else}
        Start
      {/if}
    </button>

    <button
      class="btn btn-stop"
      disabled={!canStop}
      on:click={handleStop}
      aria-label="Stop {service.label}"
    >
      {#if service.status === 'stopping'}
        Stopping…
      {:else}
        Stop
      {/if}
    </button>
  </div>
</div>

<style>
  .card {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-lg);
    padding: var(--space-6);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    transition: border-color var(--transition-base), box-shadow var(--transition-base);
  }

  .card.running {
    border-color: var(--color-status-running);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--color-status-running) 20%, transparent);
  }

  .card.stopped {
    border-color: var(--color-border);
  }

  .card.transitioning {
    border-color: var(--color-status-starting);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--color-status-starting) 20%, transparent);
  }

  /* ── Header ── */
  .card-header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .status-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
    background: var(--color-status-unknown);
    transition: background var(--transition-base);
  }

  .running  .status-dot { background: var(--color-status-running); }
  .stopped  .status-dot { background: var(--color-status-stopped); }
  .transitioning .status-dot {
    background: var(--color-status-starting);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50%       { opacity: 0.4; }
  }

  .service-name {
    font-size: var(--font-size-lg);
    font-weight: 600;
    flex: 1;
  }

  .status-badge {
    font-size: var(--font-size-xs);
    font-weight: 500;
    padding: 2px var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    color: var(--color-text-muted);
    letter-spacing: 0.04em;
  }

  .running .status-badge {
    background: color-mix(in srgb, var(--color-status-running) 15%, transparent);
    color: var(--color-status-running);
  }

  /* ── Actions ── */
  .card-actions {
    display: flex;
    gap: var(--space-3);
  }

  .btn {
    flex: 1;
    padding: var(--space-2) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 500;
    border: 1px solid transparent;
    transition: background var(--transition-fast), opacity var(--transition-fast);
  }

  .btn:disabled {
    opacity: 0.38;
    cursor: not-allowed;
  }

  .btn-start {
    background: var(--color-primary);
    color: #fff;
  }

  .btn-start:not(:disabled):hover {
    background: color-mix(in srgb, var(--color-primary) 80%, #fff);
  }

  .btn-stop {
    background: transparent;
    border-color: var(--color-border);
    color: var(--color-text-muted);
  }

  .btn-stop:not(:disabled):hover {
    background: var(--color-surface-2);
    color: var(--color-text);
  }
</style>
