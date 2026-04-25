<script lang="ts">
  interface Props {
    onClose: () => void;
  }
  const { onClose }: Props = $props();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') onClose();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="overlay" role="presentation" onclick={onClose}>
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Keyboard shortcuts" tabindex="-1" onclick={(e) => e.stopPropagation()}>
    <h2 class="dialog-title">Keyboard Shortcuts</h2>
    <table class="shortcuts-table">
      <tbody>
        <tr><td class="key">F5 / Ctrl+R</td><td>Refresh directory</td></tr>
        <tr><td class="key">Ctrl+A</td><td>Select all</td></tr>
        <tr><td class="key">Delete</td><td>Delete selected symlinks</td></tr>
        <tr><td class="key">Space</td><td>Toggle disable/enable focused row</td></tr>
        <tr><td class="key">F2</td><td>Rename selected symlink</td></tr>
        <tr><td class="key">Ctrl+Enter</td><td>Open target location in file manager</td></tr>
        <tr><td class="key">Drag row</td><td>Drag symlink(s) to another app (e.g. Nautilus)</td></tr>
        <tr><td class="key">?</td><td>Show this help</td></tr>
      </tbody>
    </table>
    <div class="dialog-actions">
      <button class="primary" onclick={onClose}>Close</button>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 500;
  }

  .dialog {
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    box-shadow: 0 4px 24px rgba(0, 0, 0, 0.18);
    padding: var(--space-6);
    min-width: 340px;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .dialog-title {
    font-size: 1.1rem;
    font-weight: 600;
    color: var(--color-text);
  }

  .shortcuts-table {
    border-collapse: collapse;
    width: 100%;
  }

  .shortcuts-table tr + tr td {
    border-top: 1px solid var(--color-border);
  }

  .shortcuts-table td {
    padding: var(--space-2) var(--space-3);
    font-size: 0.875rem;
    vertical-align: middle;
  }

  .key {
    font-family: monospace;
    font-size: 0.82rem;
    white-space: nowrap;
    color: var(--color-text);
    background: var(--color-surface-alt);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-sm);
    padding: 2px var(--space-2) !important;
    width: 1px;
  }

  .dialog-actions {
    display: flex;
    justify-content: flex-end;
  }
</style>
