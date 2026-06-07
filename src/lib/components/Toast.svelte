<script lang="ts">
  import { toast, type Toast } from '$lib/stores/toast';

  function icon(variant: Toast['variant']): string {
    return { success: '✅', error: '❌', warning: '⚠️', info: 'ℹ️' }[variant];
  }
</script>

<div class="toast-container" aria-live="polite" aria-label="Notifications">
  {#each $toast as t (t.id)}
    <div class="toast toast-{t.variant}" role="alert">
      <span class="toast-icon">{icon(t.variant)}</span>
      <span class="toast-message">{t.message}</span>
      <button
        class="toast-dismiss"
        on:click={() => toast.dismiss(t.id)}
        aria-label="Dismiss"
      >✕</button>
    </div>
  {/each}
</div>

<style>
  .toast-container {
    position: fixed;
    bottom: var(--space-8);
    right: var(--space-8);
    z-index: 9999;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 380px;
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-lg);
    background: var(--color-surface);
    border-left: 4px solid;
    animation: slide-in 200ms ease;
  }

  @keyframes slide-in {
    from { transform: translateX(120%); opacity: 0; }
    to   { transform: translateX(0);   opacity: 1; }
  }

  .toast-success { border-color: var(--color-success); }
  .toast-error   { border-color: var(--color-error); }
  .toast-warning { border-color: var(--color-warning); }
  .toast-info    { border-color: var(--color-info); }

  .toast-icon { font-size: 1rem; flex-shrink: 0; }

  .toast-message {
    flex: 1;
    font-size: var(--font-size-sm);
    line-height: 1.4;
  }

  .toast-dismiss {
    background: none;
    border: none;
    color: var(--color-text-muted);
    cursor: pointer;
    font-size: var(--font-size-sm);
    padding: 2px;
    border-radius: var(--radius-sm);
    flex-shrink: 0;
  }

  .toast-dismiss:hover {
    color: var(--color-text);
    background: var(--color-surface-2);
  }
</style>
