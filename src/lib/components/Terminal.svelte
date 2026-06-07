<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';

  export let project: string | null = null;
  export let env: Record<string, string> = {};

  let container: HTMLElement;
  let term: import('xterm').Terminal | null = null;
  let fitAddon: import('xterm-addon-fit').FitAddon | null = null;
  let ptyId: string | null = null;
  let unlistenOutput: UnlistenFn | null = null;
  let resizeObserver: ResizeObserver | null = null;

  onMount(async () => {
    // Dynamic import — xterm is only available in Tauri (not SSR)
    const { Terminal } = await import('xterm');
    const { FitAddon } = await import('xterm-addon-fit');

    term = new Terminal({
      theme: {
        background: '#0f1117',
        foreground: '#e2e8f0',
        cursor: '#6c63ff',
        selectionBackground: 'rgba(108, 99, 255, 0.3)',
      },
      fontFamily: '"JetBrains Mono", "Fira Code", monospace',
      fontSize: 14,
      lineHeight: 1.5,
      cursorBlink: true,
      scrollback: 2000,
    });

    fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(container);
    fitAddon.fit();

    // Spawn PTY on the Rust side
    try {
      const projectEnv: Record<string, string> = {
        ...env,
        ...(project ? { LARABU_PROJECT: project } : {}),
      };

      ptyId = await invoke<string>('spawn_pty', {
        cwd: project
          ? `${await invoke<string>('get_www_root')}/${project}`
          : '~',
        env: projectEnv,
        cols: term.cols,
        rows: term.rows,
      });

      // Forward PTY output → terminal
      unlistenOutput = await listen<string>(`pty://output/${ptyId}`, ({ payload }) => {
        term?.write(payload);
      });

      // Forward keystrokes → PTY
      term.onData((data) => {
        invoke('write_pty', { id: ptyId, data }).catch(console.error);
      });

      // Resize on terminal resize
      term.onResize(({ cols, rows }) => {
        invoke('resize_pty', { id: ptyId, cols, rows }).catch(console.error);
      });

    } catch (err) {
      term.writeln(`\r\n\x1b[31mFailed to start terminal: ${err}\x1b[0m`);
    }

    // Fit on container resize
    resizeObserver = new ResizeObserver(() => fitAddon?.fit());
    resizeObserver.observe(container);
  });

  onDestroy(() => {
    unlistenOutput?.();
    resizeObserver?.disconnect();
    if (ptyId) invoke('kill_pty', { id: ptyId }).catch(() => {});
    term?.dispose();
  });
</script>

<div class="terminal-wrap">
  <div class="terminal-header">
    <span class="terminal-title">
      {project ? `📁 ${project}` : '⌨️ Terminal'}
    </span>
  </div>
  <div class="terminal-body" bind:this={container}></div>
</div>

<style>
  .terminal-wrap {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #0f1117;
    border-radius: var(--radius-lg);
    overflow: hidden;
    border: 1px solid var(--color-border);
  }

  .terminal-header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-4);
    background: var(--color-surface);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
  }

  .terminal-title {
    font-size: var(--font-size-sm);
    color: var(--color-text-muted);
    font-family: var(--font-mono);
  }

  .terminal-body {
    flex: 1;
    padding: var(--space-2);
    overflow: hidden;
  }

  /* xterm.js needs these */
  :global(.xterm) {
    height: 100%;
  }
  :global(.xterm-viewport) {
    border-radius: 0;
  }
</style>
