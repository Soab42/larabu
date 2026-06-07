<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { createEventDispatcher } from 'svelte';
  import { toast } from '$lib/stores/toast';

  const dispatch = createEventDispatcher<{ done: void }>();

  interface DepCheck {
    name: string;
    present: boolean;
    required: boolean;
    install_hint: string;
  }

  let step: 'check' | 'install-ca' | 'done' = 'check';
  let deps: DepCheck[] = [];
  let checking = true;
  let installingCa = false;

  async function runChecks() {
    checking = true;
    try {
      deps = await invoke<DepCheck[]>('check_dependencies');
    } catch (e) {
      toast.error(`Dependency check failed: ${e}`);
    } finally {
      checking = false;
    }
  }

  async function installCa() {
    installingCa = true;
    try {
      await invoke<void>('install_mkcert_ca');
      step = 'done';
      toast.success('mkcert CA installed — HTTPS is ready!');
    } catch (e) {
      toast.error(`CA install failed: ${e}`);
    } finally {
      installingCa = false;
    }
  }

  async function skipCa() {
    step = 'done';
  }

  function finish() {
    dispatch('done');
  }

  $: allRequired = deps.filter(d => d.required);
  $: missingRequired = allRequired.filter(d => !d.present);
  $: canProceed = missingRequired.length === 0;

  runChecks();
</script>

<div class="wizard">
  <div class="wizard-header">
    <span class="logo">🐧</span>
    <h1 class="title">Welcome to Larabu</h1>
    <p class="subtitle">Let's get your local dev environment ready.</p>
  </div>

  <!-- Step 1: Dependency check -->
  {#if step === 'check'}
    <section class="step">
      <h2 class="step-title">System check</h2>

      {#if checking}
        <p class="muted">Checking dependencies…</p>
      {:else}
        <ul class="dep-list">
          {#each deps as dep}
            <li class="dep-item">
              <span class="dep-icon">{dep.present ? '✅' : dep.required ? '❌' : '⚠️'}</span>
              <span class="dep-name">{dep.name}</span>
              {#if !dep.present}
                <code class="dep-hint">{dep.install_hint}</code>
              {/if}
            </li>
          {/each}
        </ul>

        {#if !canProceed}
          <div class="alert">
            <strong>Some required dependencies are missing.</strong>
            Install them and click "Re-check" before continuing.
          </div>
          <button class="btn secondary" on:click={runChecks}>Re-check</button>
        {:else}
          <button class="btn primary" on:click={() => (step = 'install-ca')}>
            Continue →
          </button>
        {/if}
      {/if}
    </section>

  <!-- Step 2: mkcert CA install -->
  {:else if step === 'install-ca'}
    <section class="step">
      <h2 class="step-title">Install local SSL certificate authority</h2>
      <p class="body">
        Larabu uses <strong>mkcert</strong> to generate trusted HTTPS certificates
        for your local projects. Installing the CA will prompt for your password once.
      </p>
      <div class="btn-row">
        <button class="btn primary" on:click={installCa} disabled={installingCa}>
          {installingCa ? 'Installing…' : 'Install CA (recommended)'}
        </button>
        <button class="btn ghost" on:click={skipCa} disabled={installingCa}>
          Skip for now
        </button>
      </div>
    </section>

  <!-- Step 3: Done -->
  {:else}
    <section class="step done-step">
      <span class="done-icon">🎉</span>
      <h2 class="step-title">You're all set!</h2>
      <p class="body">
        Larabu is ready. Drop a folder into <code>~/larabu/www/</code> to create
        your first project.
      </p>
      <button class="btn primary" on:click={finish}>Open Larabu</button>
    </section>
  {/if}
</div>

<style>
  .wizard {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-8);
    max-width: 520px;
    margin: 0 auto;
    padding: var(--space-12) var(--space-8);
    min-height: 100vh;
  }

  .wizard-header { text-align: center; }
  .logo { font-size: 3rem; display: block; margin-bottom: var(--space-4); }
  .title { font-size: 2rem; font-weight: 700; }
  .subtitle { font-size: var(--font-size-md); color: var(--color-text-muted); margin-top: var(--space-2); }

  .step {
    width: 100%;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-xl);
    padding: var(--space-8);
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .step-title { font-size: var(--font-size-xl); font-weight: 600; }
  .body { font-size: var(--font-size-sm); line-height: 1.6; color: var(--color-text-muted); }
  .muted { color: var(--color-text-muted); font-size: var(--font-size-sm); }

  .dep-list { list-style: none; display: flex; flex-direction: column; gap: var(--space-3); }

  .dep-item {
    display: grid;
    grid-template-columns: 24px 1fr;
    grid-template-rows: auto auto;
    gap: 0 var(--space-3);
    align-items: start;
  }

  .dep-icon { grid-row: 1 / 3; font-size: 1rem; padding-top: 2px; }
  .dep-name { font-size: var(--font-size-sm); font-weight: 500; }
  .dep-hint { font-size: var(--font-size-xs); color: var(--color-error); font-family: var(--font-mono); }

  .alert {
    background: color-mix(in srgb, var(--color-error) 10%, transparent);
    border: 1px solid var(--color-error);
    border-radius: var(--radius-md);
    padding: var(--space-4);
    font-size: var(--font-size-sm);
    color: var(--color-error);
  }

  .btn-row { display: flex; gap: var(--space-3); }

  .btn {
    padding: var(--space-3) var(--space-6);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 600;
    border: 1px solid transparent;
    cursor: pointer;
    transition: background var(--transition-fast);
  }

  .btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn.primary { background: var(--color-primary); color: #fff; }
  .btn.primary:not(:disabled):hover { background: color-mix(in srgb, var(--color-primary) 80%, #fff); }
  .btn.secondary { background: var(--color-surface-2); color: var(--color-text); border-color: var(--color-border); }
  .btn.secondary:hover { background: var(--color-border); }
  .btn.ghost { background: transparent; border-color: var(--color-border); color: var(--color-text-muted); }
  .btn.ghost:hover { background: var(--color-surface-2); }

  .done-step { align-items: center; text-align: center; }
  .done-icon { font-size: 3rem; }

  code {
    font-family: var(--font-mono);
    background: var(--color-surface-2);
    padding: 1px 5px;
    border-radius: var(--radius-sm);
    font-size: 0.85em;
  }
</style>
