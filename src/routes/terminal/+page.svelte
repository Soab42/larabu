<script lang="ts">
  import { page } from '$app/stores';
  import Terminal from '$lib/components/Terminal.svelte';

  // Optional: ?project=myapp query param pre-selects project context
  $: project = $page.url.searchParams.get('project');
</script>

<svelte:head>
  <title>Terminal — Larabu</title>
</svelte:head>

<div class="page">
  <header class="topbar">
    <h1 class="page-title">Terminal</h1>
    {#if project}
      <span class="project-badge">📁 {project}</span>
    {/if}
  </header>

  <div class="terminal-container">
    <Terminal {project} />
  </div>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .topbar {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-8);
    border-bottom: 1px solid var(--color-border);
    background: var(--color-bg);
    flex-shrink: 0;
  }

  .page-title {
    font-size: var(--font-size-xl);
    font-weight: 600;
  }

  .project-badge {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
    background: var(--color-surface-2);
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-md);
    font-family: var(--font-mono);
  }

  .terminal-container {
    flex: 1;
    overflow: hidden;
    padding: var(--space-4);
  }
</style>
