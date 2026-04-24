<script lang="ts">
  import { onMount } from 'svelte';
  import PathBar from '$lib/components/PathBar.svelte';
  import DropZone from '$lib/components/DropZone.svelte';
  import SymlinkList from '$lib/components/SymlinkList.svelte';
  import ThemeToggle from '$lib/components/ThemeToggle.svelte';
  import { currentDirectory, activeEntries, disabledEntries, theme, isLoading, errorMessage } from '$lib/stores';
  import { listDirectory, loadConfig } from '$lib/api';
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import '../styles/base.css';
  import '../styles/light.css';
  import '../styles/dark.css';

  let systemDark = $state(false);

  function resolvedTheme(t: string, dark: boolean) {
    if (t === 'system') return dark ? 'dark' : 'light';
    return t;
  }

  async function loadDirectory(path: string) {
    errorMessage.set(null);
    isLoading.set(true);
    try {
      const listing = await listDirectory(path);
      currentDirectory.set(listing.path);
      activeEntries.set(listing.active);
      disabledEntries.set(listing.disabled);
    } catch (e: any) {
      errorMessage.set(e?.message ?? String(e));
    } finally {
      isLoading.set(false);
    }
  }

  onMount(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    systemDark = mq.matches;
    const listener = (e: MediaQueryListEvent) => { systemDark = e.matches; };
    mq.addEventListener('change', listener);

    loadConfig().then(cfg => {
      theme.set(cfg.theme);
      if (cfg.last_directory) {
        loadDirectory(cfg.last_directory);
      }
    }).catch(() => {
      // Config load errors are non-fatal
    });

    return () => mq.removeEventListener('change', listener);
  });

  function handleNavigate(path: string) {
    loadDirectory(path);
  }

  async function handlePick() {
    const selected = await openDialog({ directory: true, multiple: false });
    if (typeof selected === 'string' && selected) {
      loadDirectory(selected);
    }
  }

  function handleDrop(paths: string[]) {
    // Will be wired in Phase 5
    console.log('dropped:', paths);
  }

  $effect(() => {
    document.documentElement.dataset.theme = resolvedTheme($theme, systemDark);
  });
</script>

<div class="layout">
  <header class="toolbar">
    <PathBar onNavigate={handleNavigate} onPick={handlePick} />
    <ThemeToggle />
  </header>

  <DropZone onDrop={handleDrop}>
    <SymlinkList active={$activeEntries} disabled={$disabledEntries} />

    {#if !$currentDirectory}
      <div class="no-dir-hint">
        Open a directory to manage its symlinks.
      </div>
    {/if}
  </DropZone>

  <footer class="status-bar">
    {#if $currentDirectory}
      {$activeEntries.length} active ·
      {$disabledEntries.length} disabled ·
      {$activeEntries.filter(e => e.broken).length} broken
    {:else}
      No directory open
    {/if}
  </footer>
</div>

<style>
  .layout {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
    background: var(--color-bg);
    color: var(--color-text);
  }

  .toolbar {
    display: flex;
    align-items: stretch;
    flex-shrink: 0;
    background: var(--color-surface);
    border-bottom: 1px solid var(--color-border);
  }

  .toolbar :global(.path-bar) {
    flex: 1;
    border-bottom: none;
  }

  .toolbar :global(.theme-toggle) {
    align-self: center;
    margin: 0 var(--space-2);
    flex-shrink: 0;
  }

  .no-dir-hint {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--color-text-muted);
    font-style: italic;
    pointer-events: none;
  }

  .status-bar {
    flex-shrink: 0;
    padding: var(--space-1) var(--space-4);
    background: var(--color-surface);
    border-top: 1px solid var(--color-border);
    font-size: 0.8rem;
    color: var(--color-text-muted);
  }
</style>
