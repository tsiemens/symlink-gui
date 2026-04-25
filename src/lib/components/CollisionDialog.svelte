<script lang="ts">
  import { onMount } from 'svelte';

  interface Props {
    fileName: string;
    showKeepBoth?: boolean;
    onReplace: () => void;
    onKeepBoth: () => void;
    onCancel: () => void;
  }

  const { fileName, showKeepBoth = true, onReplace, onKeepBoth, onCancel }: Props = $props();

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
    aria-label="Name collision"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <p class="message">
      A symlink named <strong>{fileName}</strong> already exists in this directory.
    </p>
    <div class="actions">
      <button onclick={onCancel}>Cancel</button>
      {#if showKeepBoth}
        <button onclick={onKeepBoth}>Keep Both</button>
      {/if}
      <button class="danger" onclick={onReplace}>Replace</button>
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
    margin-bottom: var(--space-4);
    line-height: 1.5;
    color: var(--color-text);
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
