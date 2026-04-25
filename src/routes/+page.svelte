<script lang="ts">
  import { onMount } from 'svelte';
  import PathBar from '$lib/components/PathBar.svelte';
  import DropZone from '$lib/components/DropZone.svelte';
  import SymlinkList from '$lib/components/SymlinkList.svelte';
  import ThemeToggle from '$lib/components/ThemeToggle.svelte';
  import SettingsMenu from '$lib/components/SettingsMenu.svelte';
  import CollisionDialog from '$lib/components/CollisionDialog.svelte';
  import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
  import Toast from '$lib/components/Toast.svelte';
  import HelpDialog from '$lib/components/HelpDialog.svelte';
  import { currentDirectory, activeEntries, disabledEntries, selectedPaths, theme, targetDisplayMode, isLoading, errorMessage, toasts } from '$lib/stores';
  import type { SymlinkEntry } from '$lib/types';
  import { listDirectory, loadConfig, saveConfig, createSymlink, resolveDropPath, disableSymlink, enableSymlink, deleteSymlink, renameSymlink, openInFileManager, getDragIconPath } from '$lib/api';
  import { open as openDialog } from '@tauri-apps/plugin-dialog';
  import '../styles/base.css';
  import '../styles/light.css';
  import '../styles/dark.css';

  type CollisionChoice = 'replace' | 'keep' | 'cancel';

  let systemDark = $state(false);
  let collisionDialog = $state<{ fileName: string; showKeepBoth: boolean; resolve: (c: CollisionChoice) => void } | null>(null);
  let confirmDelete = $state<SymlinkEntry[] | null>(null);
  let anchorPath = $state<string | null>(null);
  let helpOpen = $state(false);
  let renamingPath = $state<string | null>(null);
  let dragIconPath = $state('');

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
      saveConfig({ last_directory: listing.path, theme: $theme, target_display_mode: $targetDisplayMode }).catch(() => {});
    } catch (e: any) {
      errorMessage.set(e?.message ?? String(e));
    } finally {
      isLoading.set(false);
    }
    selectedPaths.set(new Set());
    anchorPath = null;
  }

  onMount(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    systemDark = mq.matches;
    const listener = (e: MediaQueryListEvent) => { systemDark = e.matches; };
    mq.addEventListener('change', listener);
    window.addEventListener('keydown', handleGlobalKeydown);

    getDragIconPath().then(p => { dragIconPath = p; }).catch(() => {});

    loadConfig().then(cfg => {
      theme.set(cfg.theme);
      targetDisplayMode.set(cfg.target_display_mode);
      if (cfg.last_directory) {
        loadDirectory(cfg.last_directory);
      }
    }).catch(() => {
      // Config load errors are non-fatal
    });

    // Save config whenever the theme changes (skip the initial subscription call)
    let themeInitialized = false;
    const unsubTheme = theme.subscribe((t) => {
      if (!themeInitialized) { themeInitialized = true; return; }
      saveConfig({ last_directory: $currentDirectory, theme: t, target_display_mode: $targetDisplayMode }).catch(() => {});
    });

    // Save config whenever targetDisplayMode changes (skip the initial subscription call)
    let tdmInitialized = false;
    const unsubTdm = targetDisplayMode.subscribe((m) => {
      if (!tdmInitialized) { tdmInitialized = true; return; }
      saveConfig({ last_directory: $currentDirectory, theme: $theme, target_display_mode: m }).catch(() => {});
    });

    return () => {
      mq.removeEventListener('change', listener);
      window.removeEventListener('keydown', handleGlobalKeydown);
      unsubTheme();
      unsubTdm();
    };
  });

  function handleNavigate(path: string) {
    loadDirectory(path);
  }

  function handleRefresh() {
    const dir = $currentDirectory;
    if (dir) loadDirectory(dir);
  }

  async function handleToggle(entry: SymlinkEntry) {
    const dir = $currentDirectory;
    if (!dir) return;
    try {
      if (entry.disabled) {
        await enableSymlink(entry.path);
      } else {
        await disableSymlink(entry.path);
      }
      loadDirectory(dir);
    } catch (e: any) {
      toasts.add(e?.message ?? String(e));
    }
  }

  function handleSelect(entry: SymlinkEntry, e: MouseEvent) {
    const all = [...$activeEntries, ...$disabledEntries];
    const clickedIdx = all.findIndex(en => en.path === entry.path);

    if (e.shiftKey && anchorPath !== null) {
      const anchorIdx = all.findIndex(en => en.path === anchorPath);
      const lo = Math.min(anchorIdx, clickedIdx);
      const hi = Math.max(anchorIdx, clickedIdx);
      selectedPaths.set(new Set(all.slice(lo, hi + 1).map(en => en.path)));
    } else if (e.ctrlKey || e.metaKey) {
      selectedPaths.update(s => {
        const next = new Set(s);
        if (next.has(entry.path)) next.delete(entry.path);
        else next.add(entry.path);
        return next;
      });
      anchorPath = entry.path;
    } else {
      selectedPaths.set(new Set([entry.path]));
      anchorPath = entry.path;
    }
  }

  function triggerDelete() {
    const all = [...$activeEntries, ...$disabledEntries];
    const toDelete = all.filter(e => $selectedPaths.has(e.path));
    if (toDelete.length > 0) confirmDelete = toDelete;
  }

  async function executeDelete(entries: SymlinkEntry[]) {
    confirmDelete = null;
    const dir = $currentDirectory;
    if (!dir) return;
    for (const entry of entries) {
      try {
        await deleteSymlink(entry.path);
      } catch (e: any) {
        toasts.add(e?.message ?? String(e));
      }
    }
    loadDirectory(dir);
  }

  function patchEntry(oldPath: string, newEntry: SymlinkEntry) {
    const store = newEntry.disabled ? disabledEntries : activeEntries;
    store.update(entries => {
      const idx = entries.findIndex(e => e.path === oldPath);
      if (idx === -1) return entries;
      const next = [...entries];
      next[idx] = newEntry;
      next.sort((a, b) => a.name.localeCompare(b.name));
      return next;
    });
    selectedPaths.update(s => {
      if (!s.has(oldPath)) return s;
      const next = new Set(s);
      next.delete(oldPath);
      next.add(newEntry.path);
      return next;
    });
  }

  async function handleRenameCommit(path: string, newName: string) {
    const trimmed = newName.trim();
    const all = [...$activeEntries, ...$disabledEntries];
    const entry = all.find(e => e.path === path);
    if (!entry || !trimmed || trimmed === entry.name) {
      renamingPath = null;
      return;
    }

    try {
      const renamed = await renameSymlink(path, trimmed, false);
      renamingPath = null;
      patchEntry(path, renamed);
    } catch (e: any) {
      if (e?.kind === 'collision') {
        renamingPath = null;
        const choice = await askCollision(trimmed, false);
        if (choice === 'replace') {
          try {
            const renamed = await renameSymlink(path, trimmed, true);
            patchEntry(path, renamed);
          } catch (e2: any) {
            toasts.add(e2?.message ?? String(e2));
            renamingPath = path;
          }
        } else {
          renamingPath = path;
        }
      } else {
        toasts.add(e?.message ?? String(e));
        // Stay in edit mode
      }
    }
  }

  function handleRenameCancel() {
    renamingPath = null;
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    if (helpOpen) return;
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;

    if (e.key === 'Delete') {
      triggerDelete();
    } else if ((e.ctrlKey || e.metaKey) && e.key === 'a') {
      e.preventDefault();
      const all = [...$activeEntries, ...$disabledEntries];
      selectedPaths.set(new Set(all.map(en => en.path)));
    } else if (e.key === 'F5' || ((e.ctrlKey || e.metaKey) && e.key === 'r')) {
      e.preventDefault();
      const dir = $currentDirectory;
      if (dir) loadDirectory(dir);
    } else if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
      e.preventDefault();
      const firstSelected = [...$selectedPaths][0];
      if (firstSelected) {
        const all = [...$activeEntries, ...$disabledEntries];
        const entry = all.find(en => en.path === firstSelected);
        if (entry) {
          openInFileManager(entry.target).catch((err: any) => {
            toasts.add(err?.message ?? String(err));
          });
        }
      }
    } else if (e.key === 'F2') {
      e.preventDefault();
      if (renamingPath !== null) return;
      if ($selectedPaths.size === 1) {
        renamingPath = [...$selectedPaths][0];
      }
    } else if (e.key === '?') {
      helpOpen = true;
    }
  }

  async function handlePick() {
    const selected = await openDialog({ directory: true, multiple: false });
    if (typeof selected === 'string' && selected) {
      loadDirectory(selected);
    }
  }

  function askCollision(fileName: string, showKeepBoth = true): Promise<CollisionChoice> {
    return new Promise((resolve) => {
      collisionDialog = { fileName, showKeepBoth, resolve };
    });
  }

  function handleCollisionChoice(choice: CollisionChoice) {
    collisionDialog?.resolve(choice);
    collisionDialog = null;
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
        toasts.add(e?.message ?? String(e));
        continue;
      }

      // Skip if dropped item is the current dir or a parent of it
      if (dir === resolved || dir.startsWith(resolved + '/')) {
        toasts.add(`Cannot link a parent directory into itself: ${resolved}`);
        continue;
      }

      // Skip silently if the item is already inside the current dir
      if (resolved.startsWith(dir + '/')) {
        continue;
      }

      let overwrite = false;
      let keepBoth = false;

      if (batchChoice === 'cancel') continue;
      if (batchChoice === 'replace') overwrite = true;
      if (batchChoice === 'keep') keepBoth = true;

      try {
        await createSymlink(dir, resolved, overwrite, keepBoth);
        anyCreated = true;
      } catch (e: any) {
        if (e?.kind === 'collision' && batchChoice === null) {
          const fileName = resolved.split('/').pop() ?? resolved;
          batchChoice = await askCollision(fileName);

          if (batchChoice === 'cancel') continue;

          overwrite = batchChoice === 'replace';
          keepBoth = batchChoice === 'keep';

          try {
            await createSymlink(dir, resolved, overwrite, keepBoth);
            anyCreated = true;
          } catch (e2: any) {
            toasts.add(e2?.message ?? String(e2));
          }
        } else {
          toasts.add(e?.message ?? String(e));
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
    <button
      class="toolbar-btn"
      onclick={handleRefresh}
      disabled={!$currentDirectory || $isLoading}
      title="Refresh (F5)"
      aria-label="Refresh"
    >⟳</button>
    <ThemeToggle />
    <SettingsMenu />
    <button
      class="toolbar-btn"
      onclick={() => helpOpen = true}
      title="Keyboard shortcuts (?)"
      aria-label="Keyboard shortcuts"
    >?</button>
  </header>

  <DropZone onDrop={handleDrop}>
    {#if $currentDirectory}
      <SymlinkList active={$activeEntries} disabled={$disabledEntries}
                   selected={$selectedPaths} renamingPath={renamingPath}
                   dragIconPath={dragIconPath}
                   targetDisplayMode={$targetDisplayMode}
                   currentDir={$currentDirectory}
                   onToggle={handleToggle} onSelect={handleSelect}
                   onRenameCommit={handleRenameCommit} onRenameCancel={handleRenameCancel} />
    {:else}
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

<Toast />

{#if collisionDialog}
  <CollisionDialog
    fileName={collisionDialog.fileName}
    showKeepBoth={collisionDialog.showKeepBoth}
    onReplace={() => handleCollisionChoice('replace')}
    onKeepBoth={() => handleCollisionChoice('keep')}
    onCancel={() => handleCollisionChoice('cancel')}
  />
{/if}

{#if confirmDelete}
  <ConfirmDialog
    entries={confirmDelete}
    onConfirm={() => executeDelete(confirmDelete!)}
    onCancel={() => { confirmDelete = null; }}
  />
{/if}

{#if helpOpen}
  <HelpDialog onClose={() => helpOpen = false} />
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

  .toolbar :global(.settings-menu) {
    align-self: center;
    flex-shrink: 0;
  }

  .toolbar-btn {
    align-self: center;
    margin: 0 var(--space-1);
    flex-shrink: 0;
    font-size: 1rem;
    min-width: 2rem;
    text-align: center;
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
