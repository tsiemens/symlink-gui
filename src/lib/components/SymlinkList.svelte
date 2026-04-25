<script lang="ts">
  import { tick } from 'svelte';
  import type { SymlinkEntry } from '../types';

  interface Props {
    active: SymlinkEntry[];
    disabled: SymlinkEntry[];
    selected: Set<string>;
    onToggle: (entry: SymlinkEntry) => void | Promise<void>;
    onSelect: (entry: SymlinkEntry, e: MouseEvent) => void;
  }

  const { active, disabled, selected, onToggle, onSelect }: Props = $props();

  let listEl: HTMLElement;

  function truncateMiddle(s: string, maxLen = 48): string {
    const display = s.replace(/^\/home\/[^/]+\//, '~/');
    if (display.length <= maxLen) return display;
    const half = Math.floor((maxLen - 3) / 2);
    return display.slice(0, half) + '…' + display.slice(display.length - half);
  }

  async function handleRowKey(e: KeyboardEvent, entry: SymlinkEntry) {
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      // Focus the list itself so arrow-key handling still works after the
      // toggle re-renders (and possibly re-renders again from a follow-up
      // loadDirectory). Re-focusing the specific row is fragile because the
      // row's DOM node is unmounted across the active/disabled split.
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
</script>

<div class="symlink-list" tabindex="0" bind:this={listEl} onkeydown={handleListKey}>
  {#if active.length === 0 && disabled.length === 0}
    <div class="empty-state">No symlinks in this directory.</div>
  {:else}
    {#each active as entry (entry.path)}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="row" class:broken={entry.broken} class:selected={selected.has(entry.path)}
           role="row" tabindex="0" data-path={entry.path} data-name={entry.name}
           onclick={(e) => onSelect(entry, e)}
           onkeydown={(e) => handleRowKey(e, entry)}>
        <input type="checkbox" checked={true}
               aria-label="Disable {entry.name}"
               onclick={(e) => e.stopPropagation()}
               onchange={() => onToggle(entry)} />
        <div class="row-name">
          {#if entry.broken}
            <span class="broken-badge" title="Target does not exist">⚠</span>
          {/if}
          <span class="name">{entry.name}</span>
        </div>
        <div class="row-target" title={entry.target}>
          → {truncateMiddle(entry.target)}
        </div>
      </div>
    {/each}
    {#if disabled.length > 0}
      <div class="separator">— Disabled —</div>
      {#each disabled as entry (entry.path)}
        <!-- svelte-ignore a11y_interactive_supports_focus -->
        <div class="row disabled" class:broken={entry.broken} class:selected={selected.has(entry.path)}
             role="row" tabindex="0" data-path={entry.path} data-name={entry.name}
             onclick={(e) => onSelect(entry, e)}
             onkeydown={(e) => handleRowKey(e, entry)}>
          <input type="checkbox" checked={false}
                 aria-label="Enable {entry.name}"
                 onclick={(e) => e.stopPropagation()}
                 onchange={() => onToggle(entry)} />
          <div class="row-name">
            {#if entry.broken}
              <span class="broken-badge" title="Target does not exist">⚠</span>
            {/if}
            <span class="name">{entry.name}</span>
          </div>
          <div class="row-target" title={entry.target}>
            → {truncateMiddle(entry.target)}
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
</style>
