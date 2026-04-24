<script lang="ts">
  import { onMount } from 'svelte';
  import PathBar from '$lib/components/PathBar.svelte';
  import DropZone from '$lib/components/DropZone.svelte';
  import SymlinkList from '$lib/components/SymlinkList.svelte';
  import ThemeToggle from '$lib/components/ThemeToggle.svelte';
  import CollisionDialog from '$lib/components/CollisionDialog.svelte';
  import { currentDirectory, activeEntries, disabledEntries, theme, isLoading, errorMessage } from '$lib/stores';
  import type { SymlinkEntry } from '$lib/types';
  import { listDirectory, loadConfig, createSymlink, resolveDropPath, disableSymlink, enableSymlink } from '$lib/api';
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import '../styles/base.css';
  import '../styles/light.css';
  import '../styles/dark.css';

  type CollisionChoice = 'replace' | 'keep' | 'cancel';

  let systemDark = $state(false);
  let collisionDialog = $state<{ fileName: string; resolve: (c: CollisionChoice) => void } | null>(null);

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

  async function handleToggle(entry: SymlinkEntry) {
    const dir = $currentDirectory;
    if (!dir) return;
    errorMessage.set(null);
    try {
      if (entry.disabled) {
        await enableSymlink(entry.path);
      } else {
        await disableSymlink(entry.path);
      }
      loadDirectory(dir);
    } catch (e: any) {
      errorMessage.set(e?.message ?? String(e));
    }
  }

  async function handlePick() {
    const selected = await openDialog({ directory: true, multiple: false });
    if (typeof selected === 'string' && selected) {
      loadDirectory(selected);
    }
  }

  function askCollision(fileName: string): Promise<CollisionChoice> {
    return new Promise((resolve) => {
      collisionDialog = { fileName, resolve };
    });
  }

  function handleCollisionChoice(choice: CollisionChoice) {
    collisionDialog?.resolve(choice);
    collisionDialog = null;
  }

  function keepBothName(resolvedPath: string): string {
    const fileName = resolvedPath.split('/').pop() ?? 'link';
    const dotIdx = fileName.lastIndexOf('.');
    if (dotIdx > 0) {
      return fileName.slice(0, dotIdx) + '-2' + fileName.slice(dotIdx);
    }
    return fileName + '-2';
  }

  async function handleDrop(paths: string[]) {
    const dir = $currentDirectory;
    if (!dir) return;

    let batchChoice: CollisionChoice | null = null;
    let anyCreated = false;

    for (const rawPath of paths) {
      let resolved: string;
      try {
        resolved = await resolveDropPath(rawPath);
      } catch (e: any) {
        errorMessage.set(e?.message ?? String(e));
        continue;
      }

      // Skip if dropped item is the current dir or a parent of it
      if (dir === resolved || dir.startsWith(resolved + '/')) {
        errorMessage.set(`Cannot link a parent directory into itself: ${resolved}`);
        continue;
      }

      // Skip silently if the item is already inside the current dir
      if (resolved.startsWith(dir + '/')) {
        continue;
      }

      let overwrite = false;
      let linkName: string | undefined;

      if (batchChoice === 'cancel') continue;
      if (batchChoice === 'replace') overwrite = true;
      if (batchChoice === 'keep') linkName = keepBothName(resolved);

      try {
        await createSymlink(dir, resolved, overwrite, linkName);
        anyCreated = true;
      } catch (e: any) {
        if (e?.kind === 'collision' && batchChoice === null) {
          const fileName = resolved.split('/').pop() ?? resolved;
          batchChoice = await askCollision(fileName);

          if (batchChoice === 'cancel') continue;

          overwrite = batchChoice === 'replace';
          linkName = batchChoice === 'keep' ? keepBothName(resolved) : undefined;

          try {
            await createSymlink(dir, resolved, overwrite, linkName);
            anyCreated = true;
          } catch (e2: any) {
            errorMessage.set(e2?.message ?? String(e2));
          }
        } else {
          errorMessage.set(e?.message ?? String(e));
        }
      }
    }

    if (anyCreated) {
      loadDirectory(dir);
    }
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
    <SymlinkList active={$activeEntries} disabled={$disabledEntries} onToggle={handleToggle} />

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

{#if collisionDialog}
  <CollisionDialog
    fileName={collisionDialog.fileName}
    onReplace={() => handleCollisionChoice('replace')}
    onKeepBoth={() => handleCollisionChoice('keep')}
    onCancel={() => handleCollisionChoice('cancel')}
  />
{/if}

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
