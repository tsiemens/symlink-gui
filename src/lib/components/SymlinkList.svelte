<script lang="ts">
  import type { SymlinkEntry } from '../types';

  interface Props {
    active: SymlinkEntry[];
    disabled: SymlinkEntry[];
  }

  const { active, disabled }: Props = $props();
</script>

<div class="symlink-list">
  {#if active.length === 0 && disabled.length === 0}
    <div class="empty-state">No symlinks in this directory.</div>
  {:else}
    {#each active as entry (entry.path)}
      <div class="row">{entry.name}</div>
    {/each}
    {#if disabled.length > 0}
      <div class="separator">— Disabled —</div>
      {#each disabled as entry (entry.path)}
        <div class="row disabled">{entry.name}</div>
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
    padding: var(--space-2) var(--space-4);
    border-bottom: 1px solid var(--color-border);
  }

  .row.disabled {
    color: var(--color-text-muted);
    background: var(--color-disabled-bg);
  }

  .separator {
    padding: var(--space-2) var(--space-4);
    font-size: 0.8rem;
    color: var(--color-text-muted);
    text-align: center;
    letter-spacing: 0.05em;
  }
</style>
