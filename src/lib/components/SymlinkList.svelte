<script lang="ts">
  import { tick } from 'svelte';
  import { startDrag } from '@crabnebula/tauri-plugin-drag';
  import { validateDragOut } from '$lib/api';
  import { isDraggingOut } from '$lib/stores';
  import type { SymlinkEntry, TargetDisplayMode } from '../types';

  interface Props {
    active: SymlinkEntry[];
    disabled: SymlinkEntry[];
    selected: Set<string>;
    renamingPath?: string | null;
    dragIconPath?: string;
    targetDisplayMode?: TargetDisplayMode;
    currentDir?: string | null;
    onToggle: (entry: SymlinkEntry) => void | Promise<void>;
    onSelect: (entry: SymlinkEntry, e: MouseEvent) => void;
    onRenameCommit?: (path: string, newName: string) => void;
    onRenameCancel?: () => void;
  }

  const { active, disabled, selected, renamingPath = null, dragIconPath = '', targetDisplayMode = 'absolute', currentDir = null, onToggle, onSelect, onRenameCommit, onRenameCancel }: Props = $props();

  const DRAG_THRESHOLD = 5;

  let listEl: HTMLElement;

  let pointerState: { startX: number; startY: number; path: string } | null = null;
  let draggingPaths = $state<Set<string>>(new Set());

  function truncate(s: string, maxLen = 48): string {
    if (s.length <= maxLen) return s;
    const half = Math.floor((maxLen - 3) / 2);
    return s.slice(0, half) + '…' + s.slice(s.length - half);
  }

  function relativeFrom(from: string, to: string): string {
    const fromParts = from.split('/').filter(Boolean);
    const toParts = to.split('/').filter(Boolean);
    let commonLen = 0;
    while (commonLen < fromParts.length && commonLen < toParts.length && fromParts[commonLen] === toParts[commonLen]) {
      commonLen++;
    }
    const upCount = fromParts.length - commonLen;
    const downParts = toParts.slice(commonLen);
    if (upCount === 0 && downParts.length === 0) return '.';
    return [...Array(upCount).fill('..'), ...downParts].join('/');
  }

  function displayTarget(target: string, dir: string | null, mode: TargetDisplayMode): string {
    if (mode === 'relative' && dir) {
      return relativeFrom(dir, target);
    }
    return target.replace(/^\/home\/[^/]+\//, '~/');
  }

  async function handleRowKey(e: KeyboardEvent, entry: SymlinkEntry) {
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      listEl.focus();
      await onToggle(entry);
    }
  }

  function handleListKey(e: KeyboardEvent) {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    e.preventDefault();
    const list = e.currentTarget as HTMLElement;
    const rows = Array.from(list.querySelectorAll<HTMLElement>('[role="row"]'));
    if (rows.length === 0) return;
    const idx = rows.indexOf(document.activeElement as HTMLElement);
    const next = e.key === 'ArrowDown'
      ? (idx === -1 ? 0 : Math.min(idx + 1, rows.length - 1))
      : (idx === -1 ? rows.length - 1 : Math.max(idx - 1, 0));
    rows[next].focus();
  }

  function focusAndSelect(node: HTMLInputElement, name: string) {
    node.focus();
    const dotIdx = name.lastIndexOf('.');
    if (dotIdx > 0) {
      node.setSelectionRange(0, dotIdx);
    } else {
      node.select();
    }
    return {};
  }

  let escapedRename = false;

  function handleRenameKey(e: KeyboardEvent, entry: SymlinkEntry) {
    e.stopPropagation();
    if (e.key === 'Enter') {
      e.preventDefault();
      onRenameCommit?.(entry.path, (e.target as HTMLInputElement).value);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      escapedRename = true;
      onRenameCancel?.();
    }
  }

  function handleRenameBlur(e: FocusEvent, entry: SymlinkEntry) {
    if (escapedRename) {
      escapedRename = false;
      return;
    }
    onRenameCommit?.(entry.path, (e.target as HTMLInputElement).value);
  }

  // ── Drag-out ───────────────────────────────────────────────────────────────

  function handlePointerDown(e: PointerEvent, entry: SymlinkEntry) {
    if (e.button !== 0) return;
    if (renamingPath === entry.path) return;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    pointerState = { startX: e.clientX, startY: e.clientY, path: entry.path };
  }

  async function handlePointerMove(e: PointerEvent, entry: SymlinkEntry) {
    if (!pointerState || pointerState.path !== entry.path) return;
    const dx = e.clientX - pointerState.startX;
    const dy = e.clientY - pointerState.startY;
    if (dx * dx + dy * dy < DRAG_THRESHOLD * DRAG_THRESHOLD) return;

    const dragPath = pointerState.path;
    pointerState = null;

    if (!dragIconPath) return;

    const dragSet = selected.has(dragPath) ? [...selected] : [dragPath];
    const filtered = await validateDragOut(dragSet);
    if (filtered.length === 0) return;

    draggingPaths = new Set(filtered);
    isDraggingOut.set(true);

    const clearDragState = () => {
      // Defer slightly so any drop event landing in our own window is processed
      // first (onDragDropEvent and the startDrag callback arrive on separate IPC
      // channels with no ordering guarantee; without the delay, isDraggingOut
      // can clear before the drop is checked).
      setTimeout(() => {
        draggingPaths = new Set();
        isDraggingOut.set(false);
      }, 100);
    };

    try {
      await startDrag({ item: filtered, icon: dragIconPath }, clearDragState);
    } catch {
      draggingPaths = new Set();
      isDraggingOut.set(false);
    }
  }

  function handlePointerUp() {
    pointerState = null;
  }

  function handlePointerCancel() {
    // Only relevant before threshold — once startDrag is called, its callback
    // handles cleanup. Just clear the pending pointer state.
    pointerState = null;
  }
</script>

<div class="symlink-list" tabindex="0" bind:this={listEl} onkeydown={handleListKey}>
  {#if active.length === 0 && disabled.length === 0}
    <div class="empty-state">No symlinks in this directory.</div>
  {:else}
    {#each active as entry (entry.path)}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="row" class:broken={entry.broken} class:selected={selected.has(entry.path)}
           class:dragging={draggingPaths.has(entry.path)}
           role="row" tabindex="0" data-path={entry.path} data-name={entry.name}
           draggable="false"
           onclick={(e) => { if (renamingPath !== entry.path) onSelect(entry, e); }}
           onkeydown={(e) => handleRowKey(e, entry)}
           onpointerdown={(e) => handlePointerDown(e, entry)}
           onpointermove={(e) => handlePointerMove(e, entry)}
           onpointerup={handlePointerUp}
           onpointercancel={handlePointerCancel}>
        <input type="checkbox" checked={true}
               aria-label="Disable {entry.name}"
               onclick={(e) => e.stopPropagation()}
               onchange={() => onToggle(entry)} />
        <div class="row-name">
          {#if entry.broken}
            <span class="broken-badge" title="Target does not exist">⚠</span>
          {/if}
          {#if renamingPath === entry.path}
            <input
              type="text"
              class="rename-input"
              value={entry.name}
              use:focusAndSelect={entry.name}
              onkeydown={(e) => handleRenameKey(e, entry)}
              onblur={(e) => handleRenameBlur(e, entry)}
              onclick={(e) => e.stopPropagation()}
            />
          {:else}
            <span class="name">{entry.name}</span>
          {/if}
        </div>
        <div class="row-target" title={entry.target}>
          → {truncate(displayTarget(entry.target, currentDir, targetDisplayMode))}
        </div>
      </div>
    {/each}
    {#if disabled.length > 0}
      <div class="separator">— Disabled —</div>
      {#each disabled as entry (entry.path)}
        <!-- svelte-ignore a11y_interactive_supports_focus -->
        <div class="row disabled" class:broken={entry.broken} class:selected={selected.has(entry.path)}
             class:dragging={draggingPaths.has(entry.path)}
             role="row" tabindex="0" data-path={entry.path} data-name={entry.name}
             draggable="false"
             onclick={(e) => { if (renamingPath !== entry.path) onSelect(entry, e); }}
             onkeydown={(e) => handleRowKey(e, entry)}
             onpointerdown={(e) => handlePointerDown(e, entry)}
             onpointermove={(e) => handlePointerMove(e, entry)}
             onpointerup={handlePointerUp}
             onpointercancel={handlePointerCancel}>
          <input type="checkbox" checked={false}
                 aria-label="Enable {entry.name}"
                 onclick={(e) => e.stopPropagation()}
                 onchange={() => onToggle(entry)} />
          <div class="row-name">
            {#if entry.broken}
              <span class="broken-badge" title="Target does not exist">⚠</span>
            {/if}
            {#if renamingPath === entry.path}
              <input
                type="text"
                class="rename-input"
                value={entry.name}
                use:focusAndSelect={entry.name}
                onkeydown={(e) => handleRenameKey(e, entry)}
                onblur={(e) => handleRenameBlur(e, entry)}
                onclick={(e) => e.stopPropagation()}
              />
            {:else}
              <span class="name">{entry.name}</span>
            {/if}
          </div>
          <div class="row-target" title={entry.target}>
            → {truncate(displayTarget(entry.target, currentDir, targetDisplayMode))}
          </div>
        </div>
      {/each}
    {/if}
  {/if}
</div>

<style>
  .symlink-list {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-2) 0;
  }

  .empty-state {
    padding: var(--space-6) var(--space-4);
    color: var(--color-text-muted);
    text-align: center;
    font-style: italic;
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--color-border);
    cursor: default;
  }

  .row:focus {
    outline: 2px solid var(--color-accent, #4f8ef7);
    outline-offset: -2px;
  }

  .row.selected {
    background: var(--color-selected-bg);
  }

  .row.disabled {
    color: var(--color-text-muted);
    background: var(--color-disabled-bg);
  }

  .row.disabled.selected {
    background: var(--color-selected-bg);
  }

  .row.broken .name {
    color: var(--color-danger);
  }

  .row.disabled.broken .name {
    color: color-mix(in srgb, var(--color-danger) 70%, var(--color-text-muted));
  }

  .row.dragging {
    opacity: 0.5;
  }

  .row-name {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    flex-shrink: 0;
    min-width: 8rem;
    font-weight: 500;
  }

  .broken-badge {
    color: var(--color-warning);
    font-size: 0.9em;
    flex-shrink: 0;
  }

  .row-target {
    font-family: monospace;
    font-size: 0.82rem;
    color: var(--color-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .separator {
    padding: var(--space-2) var(--space-4);
    font-size: 0.8rem;
    color: var(--color-text-muted);
    text-align: center;
    letter-spacing: 0.05em;
  }

  .rename-input {
    font: inherit;
    font-weight: 500;
    border: 1px solid var(--color-accent, #4f8ef7);
    border-radius: var(--radius-sm);
    padding: 0 var(--space-1);
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
    width: 12rem;
  }
</style>
