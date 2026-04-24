<script lang="ts">
  import { currentDirectory, isLoading, errorMessage } from '../stores';

  let inputValue = $state($currentDirectory ?? '');
  let inputEl: HTMLInputElement;

  currentDirectory.subscribe(d => {
    inputValue = d ?? '';
  });

  interface Props {
    onNavigate: (path: string) => void;
    onPick: () => void;
  }

  const { onNavigate, onPick }: Props = $props();

  function handleSubmit(e: Event) {
    e.preventDefault();
    const trimmed = inputValue.trim();
    if (trimmed) onNavigate(trimmed);
  }
</script>

<div class="path-bar">
  <span class="dir-icon" aria-hidden="true">📁</span>
  <form class="path-form" onsubmit={handleSubmit}>
    <input
      bind:this={inputEl}
      type="text"
      class="path-input"
      class:error={$errorMessage}
      bind:value={inputValue}
      placeholder="Enter directory path…"
      aria-label="Directory path"
      disabled={$isLoading}
      spellcheck={false}
    />
  </form>
  <button class="pick-btn" onclick={onPick} disabled={$isLoading}>
    Pick…
  </button>
</div>

{#if $errorMessage}
  <div class="path-error" role="alert">{$errorMessage}</div>
{/if}

<style>
  .path-bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    background: var(--color-surface);
    border-bottom: 1px solid var(--color-border);
  }

  .dir-icon {
    font-size: 1.1rem;
    flex-shrink: 0;
  }

  .path-form {
    flex: 1;
    display: flex;
  }

  .path-input {
    flex: 1;
    width: 100%;
    font-family: monospace;
    font-size: 0.9rem;
  }

  .path-input.error {
    border-color: var(--color-danger);
  }

  .pick-btn {
    flex-shrink: 0;
  }

  .path-error {
    padding: var(--space-1) var(--space-4);
    background: color-mix(in srgb, var(--color-danger) 12%, transparent);
    color: var(--color-danger);
    font-size: 0.85rem;
    border-bottom: 1px solid var(--color-border);
  }
</style>
