<script lang="ts">
  import { theme } from '../stores';
  import type { Theme } from '../types';

  const labels: Record<Theme, string> = { light: 'Light', dark: 'Dark', system: 'System' };
  const cycle: Record<Theme, Theme> = { light: 'dark', dark: 'system', system: 'light' };

  function toggle() {
    theme.update(t => cycle[t]);
  }
</script>

<button class="theme-toggle" onclick={toggle} title="Toggle theme">
  {#if $theme === 'light'}
    ☀
  {:else if $theme === 'dark'}
    ☾
  {:else}
    ◑
  {/if}
  <span class="label">{labels[$theme]}</span>
</button>

<style>
  .theme-toggle {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    font-size: 1rem;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    white-space: nowrap;
  }

  .label {
    font-size: 0.75rem;
    color: var(--color-text-muted);
  }
</style>
