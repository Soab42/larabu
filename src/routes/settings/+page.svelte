<script lang="ts">
  import { onMount } from 'svelte';
  import { getAppConfig, setAppConfig, type AppConfig } from '$lib/api/settings';
  import PortMonitor from '$lib/components/PortMonitor.svelte';
  import { theme } from '$lib/stores/theme';
  import { toast } from '$lib/stores/toast';

  let config: AppConfig = { tld: 'test', web_server: 'nginx', www_root: '~/larabu/www' };
  let loading = true;
  let saving = false;

  onMount(async () => {
    try {
      config = await getAppConfig();
    } finally {
      loading = false;
    }
  });

  async function handleSave() {
    saving = true;
    try {
      await setAppConfig(config);
      toast.success('Settings saved');
    } catch (err) {
      toast.error(`Failed to save: ${err}`);
    } finally {
      saving = false;
    }
  }
</script>

<svelte:head>
  <title>Settings — Larabu</title>
</svelte:head>

<div class="page">
  <header class="topbar">
    <h1 class="page-title">Settings</h1>
  </header>

  <div class="content">
    {#if loading}
      <p class="muted">Loading…</p>
    {:else}
      <div class="sections">

        <!-- ── General ── -->
        <section class="section">
          <h2 class="section-title">General</h2>

          <div class="field">
            <label class="field-label" for="tld">Local TLD</label>
            <input id="tld" class="input" type="text" bind:value={config.tld} />
            <p class="field-hint">Your projects will be available at <code>name.{config.tld || 'test'}</code></p>
          </div>

          <div class="field">
            <label class="field-label" for="www-root">Projects Root</label>
            <input id="www-root" class="input" type="text" bind:value={config.www_root} />
          </div>

          <div class="field">
            <label class="field-label">Default Web Server</label>
            <div class="radio-group">
              <label class="radio-label">
                <input type="radio" bind:group={config.web_server} value="nginx" />
                Nginx
              </label>
              <label class="radio-label">
                <input type="radio" bind:group={config.web_server} value="apache" />
                Apache
              </label>
            </div>
          </div>
        </section>

        <!-- ── Appearance ── -->
        <section class="section">
          <h2 class="section-title">Appearance</h2>

          <div class="field">
            <label class="field-label">Theme</label>
            <div class="theme-toggle">
              <button
                class="theme-btn"
                class:active={$theme === 'dark'}
                on:click={() => theme.apply('dark')}
              >🌙 Dark</button>
              <button
                class="theme-btn"
                class:active={$theme === 'light'}
                on:click={() => theme.apply('light')}
              >☀️ Light</button>
            </div>
          </div>
        </section>

        <!-- ── Port Monitor ── -->
        <section class="section">
          <h2 class="section-title">Port Monitor</h2>
          <PortMonitor />
        </section>

      </div>

      <div class="footer">
        <button class="btn-save" on:click={handleSave} disabled={saving}>
          {saving ? 'Saving…' : 'Save Changes'}
        </button>
      </div>
    {/if}
  </div>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .topbar {
    padding: var(--space-6) var(--space-8) var(--space-4);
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

  .content {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-8);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    max-width: 680px;
  }

  .sections {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .section-title {
    font-size: var(--font-size-md);
    font-weight: 600;
    color: var(--color-text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    border-bottom: 1px solid var(--color-border);
    padding-bottom: var(--space-2);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .field-label {
    font-size: var(--font-size-sm);
    font-weight: 500;
  }

  .field-hint {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
  }

  .input {
    padding: var(--space-2) var(--space-3);
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    color: var(--color-text);
    font-size: var(--font-size-sm);
    font-family: var(--font-mono);
  }

  .input:focus {
    outline: none;
    border-color: var(--color-primary);
  }

  code {
    font-family: var(--font-mono);
    background: var(--color-surface-2);
    padding: 1px 5px;
    border-radius: var(--radius-sm);
    font-size: 0.85em;
  }

  .radio-group {
    display: flex;
    gap: var(--space-6);
  }

  .radio-label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--font-size-sm);
    cursor: pointer;
  }

  /* ── Theme toggle ── */
  .theme-toggle {
    display: flex;
    gap: var(--space-3);
  }

  .theme-btn {
    padding: var(--space-2) var(--space-4);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface);
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
    cursor: pointer;
    transition: all var(--transition-fast);
  }

  .theme-btn.active {
    border-color: var(--color-primary);
    background: var(--color-primary-dim);
    color: var(--color-text);
  }

  .muted {
    color: var(--color-text-muted);
    font-size: var(--font-size-sm);
  }

  .footer {
    padding-top: var(--space-4);
    border-top: 1px solid var(--color-border);
  }

  .btn-save {
    padding: var(--space-3) var(--space-8);
    background: var(--color-primary);
    color: #fff;
    border: none;
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 600;
    cursor: pointer;
    transition: background var(--transition-fast);
  }

  .btn-save:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-save:not(:disabled):hover {
    background: color-mix(in srgb, var(--color-primary) 80%, #fff);
  }
</style>
