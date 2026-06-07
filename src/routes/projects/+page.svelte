<script lang="ts">
  import { onMount } from 'svelte';
  import { projects } from '$lib/stores/projects';
  import ProjectCard from '$lib/components/ProjectCard.svelte';

  // Read TLD from app config (stub — Phase 4 settings will wire this up)
  const tld = 'test';

  onMount(async () => {
    await projects.init(tld);
  });
</script>

<svelte:head>
  <title>Projects — Larabu</title>
</svelte:head>

<div class="page">
  <header class="topbar">
    <h1 class="page-title">Projects</h1>
    <p class="hint">
      Drop a folder into <code>~/larabu/www/</code> and it appears here automatically.
    </p>
  </header>

  <section class="content">
    {#if $projects.length === 0}
      <div class="empty">
        <span class="empty-icon">📂</span>
        <p class="empty-title">No projects yet</p>
        <p class="empty-hint">
          Create a folder inside <code>~/larabu/www/</code> to get started.
        </p>
      </div>
    {:else}
      <div class="grid">
        {#each $projects as project (project.name)}
          <ProjectCard {project} />
        {/each}
      </div>
    {/if}
  </section>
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

  .hint {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
    margin-top: var(--space-1);
  }

  code {
    font-family: var(--font-mono);
    background: var(--color-surface-2);
    padding: 1px 5px;
    border-radius: var(--radius-sm);
    font-size: 0.85em;
  }

  .content {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-8);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: var(--space-6);
  }

  /* ── Empty state ── */
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
    min-height: 300px;
    text-align: center;
    color: var(--color-text-muted);
  }

  .empty-icon {
    font-size: 3rem;
  }

  .empty-title {
    font-size: var(--font-size-lg);
    font-weight: 600;
    color: var(--color-text);
  }

  .empty-hint {
    font-size: var(--font-size-sm);
    max-width: 360px;
  }
</style>
