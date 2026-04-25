<script lang="ts">
  import { onMount } from 'svelte';
  import { get } from 'svelte/store';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import { isDraggingOut } from '$lib/stores';

  interface Props {
    onDrop: (paths: string[]) => void;
    children?: import('svelte').Snippet;
  }

  const { onDrop, children }: Props = $props();

  let hovering = $state(false);

  onMount(() => {
    let unlisten: (() => void) | undefined;

    getCurrentWebviewWindow()
      .onDragDropEvent((event) => {
        // Ignore external drop events while a drag-out session is in flight
        if (get(isDraggingOut)) return;
        const type = event.payload.type;
        if (type === 'enter' || type === 'over') {
          hovering = true;
        } else if (type === 'drop') {
          hovering = false;
          const paths = (event.payload as { paths: string[] }).paths;
          if (paths.length > 0) onDrop(paths);
        } else if (type === 'leave') {
          hovering = false;
        }
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => {
      unlisten?.();
    };
  });
</script>

<div class="drop-zone" class:hovering>
  {@render children?.()}
</div>

<style>
  .drop-zone {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border: 2px solid transparent;
    transition: border-color 0.1s;
  }

  .drop-zone.hovering {
    border-color: var(--color-accent);
  }
</style>
