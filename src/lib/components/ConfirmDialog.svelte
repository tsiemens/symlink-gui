<script lang="ts">
  import { onMount } from 'svelte';
  import type { SymlinkEntry } from '../types';

  interface Props {
    entries: SymlinkEntry[];
    onConfirm: () => void;
    onCancel: () => void;
  }

  const { entries, onConfirm, onCancel }: Props = $props();

  onMount(() => {
    function handleKeydown(e: KeyboardEvent) {
      if (e.key === 'Escape') onCancel();
    }
    window.addEventListener('keydown', handleKeydown);
    return () => window.removeEventListener('keydown', handleKeydown);
  });
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={onCancel}
  onkeydown={(e) => e.key === 'Escape' && onCancel()}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-label="Confirm delete"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <p class="message">
      Delete {entries.length} symlink{entries.length === 1 ? '' : 's'}?
    </p>
    <ul class="name-list">
      {#each entries.slice(0, 5) as entry}
        <li>{entry.name}</li>
      {/each}
      {#if entries.length > 5}
        <li class="overflow">… and {entries.length - 5} more</li>
      {/if}
    </ul>
    <div class="actions">
      <button onclick={onCancel}>Cancel</button>
      <button class="danger" onclick={onConfirm}>Delete</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
  }

  .dialog {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
    padding: var(--space-5) var(--space-6);
    max-width: 360px;
    width: 90%;
  }

  .message {
    margin-bottom: var(--space-3);
    color: var(--color-text);
  }

  .name-list {
    list-style: none;
    margin-bottom: var(--space-4);
    font-family: monospace;
    font-size: 0.85rem;
    color: var(--color-text-muted);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .overflow {
    font-style: italic;
  }

  .actions {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
  }

  button.danger {
    background: var(--color-danger);
    color: #fff;
    border-color: var(--color-danger);
  }

  button.danger:hover {
    background: color-mix(in srgb, var(--color-danger) 85%, black);
    border-color: color-mix(in srgb, var(--color-danger) 85%, black);
  }
</style>
