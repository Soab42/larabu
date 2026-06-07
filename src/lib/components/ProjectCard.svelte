<script lang="ts">
  import type { Project } from '$lib/api/projects';
  import { generateVhost, removeVhost, renewCert } from '$lib/api/projects';
  import SslBadge from './SslBadge.svelte';

  export let project: Project;

  let busy = false;

  async function handleGenerate() {
    busy = true;
    try {
      await generateVhost(project.name);
    } catch (err) {
      console.error(err);
    } finally {
      busy = false;
    }
  }

  async function handleRemove() {
    if (!confirm(`Remove vhost for ${project.domain}?`)) return;
    busy = true;
    try {
      await removeVhost(project.name);
    } catch (err) {
      console.error(err);
    } finally {
      busy = false;
    }
  }

  async function handleRenew() {
    busy = true;
    try {
      await renewCert(project.name);
    } catch (err) {
      console.error(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="card">
  <div class="card-header">
    <div class="name-row">
      <span class="project-icon">📁</span>
      <h2 class="project-name">{project.name}</h2>
    </div>
    <SslBadge cert={project.ssl} onRenew={handleRenew} />
  </div>

  <a class="domain-link" href="https://{project.domain}" target="_blank" rel="noreferrer">
    https://{project.domain}
  </a>

  <p class="path">{project.path}</p>

  <div class="card-actions">
    <button class="btn btn-primary" on:click={handleGenerate} disabled={busy}>
      {#if busy}Working…{:else}Configure Vhost{/if}
    </button>
    <button class="btn btn-danger" on:click={handleRemove} disabled={busy}>
      Remove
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
    gap: var(--space-3);
    transition: border-color var(--transition-base);
  }

  .card:hover {
    border-color: var(--color-primary-dim);
  }

  .card-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .project-icon {
    font-size: 1.25rem;
  }

  .project-name {
    font-size: var(--font-size-lg);
    font-weight: 600;
  }

  .domain-link {
    font-size: var(--font-size-sm);
    color: var(--color-primary);
    text-decoration: none;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .domain-link:hover {
    text-decoration: underline;
  }

  .path {
    font-size: var(--font-size-xs);
    color: var(--color-text-muted);
    font-family: var(--font-mono);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card-actions {
    display: flex;
    gap: var(--space-3);
    margin-top: var(--space-2);
  }

  .btn {
    flex: 1;
    padding: var(--space-2) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--font-size-sm);
    font-weight: 500;
    border: 1px solid transparent;
    cursor: pointer;
    transition: background var(--transition-fast);
  }

  .btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .btn-primary {
    background: var(--color-primary);
    color: #fff;
  }

  .btn-primary:not(:disabled):hover {
    background: color-mix(in srgb, var(--color-primary) 80%, #fff);
  }

  .btn-danger {
    background: transparent;
    border-color: var(--color-error);
    color: var(--color-error);
  }

  .btn-danger:not(:disabled):hover {
    background: color-mix(in srgb, var(--color-error) 10%, transparent);
  }
</style>
