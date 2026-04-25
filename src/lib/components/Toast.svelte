<script lang="ts">
  import { toasts } from '../stores';
</script>

{#if $toasts.length > 0}
  <div class="toast-container">
    {#each $toasts as toast (toast.id)}
      <div class="toast {toast.kind}" role="alert">
        <span class="toast-message">{toast.message}</span>
        <button class="toast-close" onclick={() => toasts.remove(toast.id)} aria-label="Dismiss">×</button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-container {
    position: fixed;
    bottom: var(--space-6);
    right: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    z-index: 1000;
    max-width: 420px;
    pointer-events: none;
  }

  .toast {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.18);
    font-size: 0.875rem;
    animation: slide-in 0.18s ease;
    pointer-events: all;
  }

  .toast.error {
    border-left: 3px solid var(--color-danger);
    background: color-mix(in srgb, var(--color-danger) 8%, var(--color-surface));
  }

  .toast.info {
    border-left: 3px solid var(--color-accent);
  }

  .toast-message {
    flex: 1;
    word-break: break-word;
  }

  .toast-close {
    flex-shrink: 0;
    border: none !important;
    background: none !important;
    font-size: 1.1rem;
    line-height: 1;
    padding: 0 2px;
    color: var(--color-text-muted);
  }

  .toast-close:hover {
    color: var(--color-text);
    background: none !important;
    border: none !important;
  }

  @keyframes slide-in {
    from {
      transform: translateX(40px);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }
</style>
