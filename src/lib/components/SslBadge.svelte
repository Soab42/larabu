<script lang="ts">
  import type { CertInfo } from '$lib/api/projects';

  export let cert: CertInfo | null;
  export let onRenew: (() => void) | null = null;

  $: label = !cert || !cert.exists
    ? 'No SSL'
    : cert.expiring_soon
    ? `Expiring (${cert.days_until_expiry}d)`
    : `SSL ✓`;

  $: variant = !cert || !cert.exists
    ? 'none'
    : cert.expiring_soon
    ? 'warn'
    : 'ok';
</script>

<div class="badge badge-{variant}" title={cert?.cert_path ?? ''}>
  <span class="icon">
    {#if variant === 'ok'}🔐{:else if variant === 'warn'}⚠️{:else}🔓{/if}
  </span>
  <span class="text">{label}</span>
  {#if variant === 'warn' && onRenew}
    <button class="renew-btn" on:click|stopPropagation={onRenew}>Renew</button>
  {/if}
</div>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 2px var(--space-2);
    border-radius: var(--radius-sm);
    font-size: var(--font-size-xs);
    font-weight: 500;
    white-space: nowrap;
  }

  .badge-ok {
    background: color-mix(in srgb, var(--color-success) 15%, transparent);
    color: var(--color-success);
  }

  .badge-warn {
    background: color-mix(in srgb, var(--color-warning) 15%, transparent);
    color: var(--color-warning);
  }

  .badge-none {
    background: var(--color-surface-2);
    color: var(--color-text-muted);
  }

  .renew-btn {
    background: none;
    border: 1px solid currentColor;
    color: inherit;
    border-radius: var(--radius-sm);
    padding: 1px var(--space-2);
    font-size: var(--font-size-xs);
    cursor: pointer;
    margin-left: var(--space-1);
  }

  .renew-btn:hover {
    background: color-mix(in srgb, currentColor 15%, transparent);
  }
</style>
