<script lang="ts">
  interface Props {
    onDrop: (paths: string[]) => void;
    children?: import('svelte').Snippet;
  }

  const { onDrop: _onDrop, children }: Props = $props();
</script>

<div class="drop-zone">
  {@render children?.()}
</div>

<style>
  .drop-zone {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
</style>
