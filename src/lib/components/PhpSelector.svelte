<script lang="ts">
  import { onMount } from 'svelte';
  import { phpVersions } from '$lib/stores/php';
  import { setProjectPhp, installPhpVersion } from '$lib/api/php';

  export let project: string;
  export let currentVersion: string | null = null;

  let installing = false;
  let installVersion = '';
  let saving = false;
  let selected = currentVersion ?? '';

  onMount(() => {
    phpVersions.refresh();
  });

  async function handleSave() {
    if (!selected) return;
    saving = true;
    try {
      await setProjectPhp(project, selected);
      currentVersion = selected;
    } catch (err) {
      console.error(err);
    } finally {
      saving = false;
    }
  }

  async function handleInstall() {
    if (!installVersion) return;
    installing = true;
    try {
      await installPhpVersion(installVersion);
      await phpVersions.refresh();
    } catch (err) {
      console.error(err);
    } finally {
      installing = false;
      installVersion = '';
    }
  }
</script>

<div class="php-selector">
  <label class="label" for="php-select-{project}">PHP Version</label>

  <div class="select-row">
    {#if $phpVersions.length > 0}
      <select
        id="php-select-{project}"
        class="select"
        bind:value={selected}
      >
        <option value="">— use global default —</option>
        {#each $phpVersions as v (v.version)}
          <option value={v.version}>PHP {v.version}</option>
        {/each}
      </select>
      <button class="btn btn-save" on:click={handleSave} disabled={saving || !selected}>
        {saving ? 'Saving…' : 'Apply'}
      </button>
    {:else}
      <p class="no-php">No PHP versions detected.</p>
    {/if}
  </div>

  {#if currentVersion}
    <p class="current">Active: <strong>PHP {currentVersion}</strong></p>
  {/if}

  <details class="install-section">
    <summary>Install a PHP version…</summary>
    <div class="install-row">
      <input
        type="text"
        class="input"
        placeholder="e.g. 8.3"
        bind:value={installVersion}
      />
      <button
        class="btn btn-install"
        on:click={handleInstall}
        disabled={installing || !installVersion}
      >
        {installing ? 'Installing…' : 'Install'}
      </button>
    </div>
    <p class="install-hint">
      Requires network access and will prompt for authentication.
    </p>
  </details>
</div>

<style>
  .php-selector {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .label {
    font-size: var(--font-size-sm);
    font-weight: 600;
    color: var(--color-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .select-row, .install-row {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  .select, .input {
    flex: 1;
    padding: var(--space-2) var(--space-3);
    background: var(--color-surface-2);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    color: var(--color-text);
    font-size: var(--font-size-sm);
    font-family: inherit;
  }

  .select:focus, .input:focus {
    outline: none;
    border-color: var(--color-primary);
  }

  .btn {
    padding: var(--space-2) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 500;
    border: 1px solid transparent;
    cursor: pointer;
    white-space: nowrap;
    transition: background var(--transition-fast);
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .btn-save {
    background: var(--color-primary);
    color: #fff;
  }

  .btn-save:not(:disabled):hover {
    background: color-mix(in srgb, var(--color-primary) 80%, #fff);
  }

  .btn-install {
    background: var(--color-surface);
    border-color: var(--color-border);
    color: var(--color-text);
  }

  .btn-install:not(:disabled):hover {
    background: var(--color-surface-2);
  }

  .current {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .no-php {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
  }

  .install-section {
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    padding: var(--space-3);
  }

  .install-section summary {
    cursor: pointer;
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
    user-select: none;
  }

  .install-section[open] summary {
    margin-bottom: var(--space-3);
  }

  .install-hint {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    margin-top: var(--space-2);
  }
</style>
