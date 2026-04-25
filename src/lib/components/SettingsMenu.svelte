<script lang="ts">
  import { targetDisplayMode } from '$lib/stores';

  let open = $state(false);
  let triggerEl = $state<HTMLButtonElement | null>(null);
  let panelEl = $state<HTMLDivElement | null>(null);

  function handleTrigger() {
    open = !open;
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      open = false;
      triggerEl?.focus();
    }
  }

  function handleWindowPointerDown(e: PointerEvent) {
    if (!open) return;
    const target = e.target as Node;
    if (triggerEl?.contains(target) || panelEl?.contains(target)) return;
    open = false;
  }

  function toggleRelative() {
    targetDisplayMode.update(m => m === 'relative' ? 'absolute' : 'relative');
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} onpointerdown={handleWindowPointerDown} />

<div class="settings-menu">
  <button
    class="settings-trigger"
    bind:this={triggerEl}
    onclick={handleTrigger}
    aria-haspopup="menu"
    aria-expanded={open}
    title="Settings"
    aria-label="Settings"
  >⚙</button>
  {#if open}
    <div class="settings-panel" role="menu" bind:this={panelEl}>
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div
        class="menu-item"
        role="menuitemcheckbox"
        aria-checked={$targetDisplayMode === 'relative'}
        onclick={toggleRelative}
        onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggleRelative(); } }}
        tabindex="0"
      >
        <input type="checkbox" checked={$targetDisplayMode === 'relative'}
               tabindex="-1"
               onclick={(e) => e.stopPropagation()}
               onchange={toggleRelative} />
        <span>Show targets as relative paths</span>
      </div>
    </div>
  {/if}
</div>

<style>
  .settings-menu {
    position: relative;
  }

  .settings-trigger {
    align-self: center;
    margin: 0 var(--space-1);
    font-size: 1rem;
    min-width: 2rem;
    text-align: center;
  }

  .settings-panel {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius-md);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.15);
    min-width: 230px;
    z-index: 200;
    padding: var(--space-1) 0;
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    cursor: default;
    font-size: 0.875rem;
    user-select: none;
  }

  .menu-item:hover,
  .menu-item:focus {
    background: var(--color-selected-bg);
    outline: none;
  }

  .menu-item input[type="checkbox"] {
    flex-shrink: 0;
    cursor: default;
    pointer-events: none;
  }
</style>
