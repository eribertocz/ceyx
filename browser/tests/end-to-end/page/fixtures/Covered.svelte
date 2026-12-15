<!--
  A screen with a header and a bar that stick to the top and to the bottom, as on a narrow width
  (DSG-5.7, NAV-2.3): the root scrolls, and its scroll padding keeps a focused control clear of
  both.
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { Button, keepFocusClear } from "../../../../src/base_components";

  const CONTROLS = Array.from({ length: 30 }, (_, index) => index);

  onMount(() => keepFocusClear(document.documentElement));
</script>

<header class="header" data-covers="top">
  <Button text="screen.home" onActivate={() => {}} />
</header>
<div class="controls">
  {#each CONTROLS as index (index)}
    <Button text="common.continue" onActivate={() => {}} />
  {/each}
</div>
<nav class="bar" data-covers="bottom">
  <Button text="frame.more" onActivate={() => {}} />
</nav>

<style>
  .header {
    position: sticky;
    inset-block-start: 0;
    padding-block: var(--space-16);
    background-color: var(--color-surface-raised-1);
    z-index: var(--layer-1);
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .bar {
    position: sticky;
    inset-block-end: 0;
    padding-block: var(--space-16);
    background-color: var(--color-surface-raised-1);
    z-index: var(--layer-1);
  }
</style>
