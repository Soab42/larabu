<script lang="ts">
  import type { ServiceState } from '$lib/stores/services';
  import { startService, stopService } from '$lib/api/services';
  import { openAdminer, openTablePlus, openDBeaver } from '$lib/api/database';
  import { toast } from '$lib/stores/toast';

  export let service: ServiceState;

  $: isRunning = service.status === 'running';
  $: isTransitioning = service.status === 'starting' || service.status === 'stopping';

  async function handleStart() {
    try { await startService(service.name); }
    catch (e) { toast.error(`Failed to start ${service.label}: ${e}`); }
  }

  async function handleStop() {
    try { await stopService(service.name); }
    catch (e) { toast.error(`Failed to stop ${service.label}: ${e}`); }
  }

  async function handleAdminer() {
    try { await openAdminer(); }
    catch (e) { toast.error(`Cannot open Adminer: ${e}`); }
  }

  async function handleTablePlus() {
    try { await openTablePlus(); }
    catch (e) { toast.error(`Cannot open TablePlus: ${e}`); }
  }

  async function handleDBeaver() {
    try { await openDBeaver(); }
    catch (e) { toast.error(`Cannot open DBeaver: ${e}`); }
  }
</script>

<div class="card" class:running={isRunning} class:transitioning={isTransitioning}>
  <div class="header">
    <span class="dot"
      class:green={isRunning}
      class:red={!isRunning && !isTransitioning}
      class:amber={isTransitioning}
    ></span>
    <h2 class="title">{service.label}</h2>
    <span class="status">{service.status}</span>
  </div>

  <div class="controls">
    <button class="btn primary" disabled={isRunning || isTransitioning} on:click={handleStart}>
      Start
    </button>
    <button class="btn ghost" disabled={!isRunning || isTransitioning} on:click={handleStop}>
      Stop
    </button>
  </div>

  {#if service.name === 'mysql'}
    <div class="launchers">
      <span class="launchers-label">Open with</span>
      <button class="launcher-btn" on:click={handleAdminer} title="Open Adminer">
        🗄️ Adminer
      </button>
      <button class="launcher-btn" on:click={handleTablePlus} title="Open TablePlus">
        🔵 TablePlus
      </button>
      <button class="launcher-btn" on:click={handleDBeaver} title="Open DBeaver">
        🦫 DBeaver
      </button>
    </div>
  {/if}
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
    transition: border-color var(--transition-base);
  }

  .card.running { border-color: var(--color-success); }
  .card.transitioning { border-color: var(--color-warning); }

  .header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .dot.green { background: var(--color-success); }
  .dot.red   { background: var(--color-error); }
  .dot.amber { background: var(--color-warning); animation: pulse 1.2s ease infinite; }

  @keyframes pulse { 0%,100%{opacity:1}50%{opacity:.4} }

  .title { font-size: var(--font-size-lg); font-weight: 600; flex: 1; }

  .status {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    text-transform: capitalize;
    background: var(--color-surface-2);
    padding: 2px 8px;
    border-radius: var(--radius-sm);
  }

  .controls { display: flex; gap: var(--space-3); }

  .btn {
    flex: 1;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 500;
    border: 1px solid transparent;
    cursor: pointer;
    transition: background var(--transition-fast);
  }

  .btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn.primary { background: var(--color-primary); color: #fff; }
  .btn.primary:not(:disabled):hover { background: color-mix(in srgb, var(--color-primary) 80%, #fff); }
  .btn.ghost { background: transparent; border-color: var(--color-border); color: var(--color-text-muted); }
  .btn.ghost:not(:disabled):hover { background: var(--color-surface-2); color: var(--color-text); }

  .launchers {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    padding-top: var(--space-2);
    border-top: 1px solid var(--color-border);
  }

  .launchers-label {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    margin-right: var(--space-1);
  }

  .launcher-btn {
    background: var(--color-surface-2);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    padding: 4px var(--space-3);
    font-size: var(--font-size-xs);
    cursor: pointer;
    color: var(--color-text);
    transition: background var(--transition-fast);
  }

  .launcher-btn:hover { background: var(--color-primary-dim); border-color: var(--color-primary); }
</style>
