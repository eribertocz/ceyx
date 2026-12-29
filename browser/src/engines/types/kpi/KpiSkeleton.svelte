<!--
  The shape of a card while its figures are awaited (DSG-6.3, DSH-6.11): its title, its value, its
  comparison and its trend, in the places they will have; still, whatever the motion.
-->
<script lang="ts">
  import type { SizeClass } from "../../panel/size_class";

  /** The properties of the shape. */
  interface Properties {
    /** The size class of the panel. */
    sizeClass: SizeClass;
  }

  const { sizeClass }: Properties = $props();

  const isLeast = $derived(sizeClass === "very_small");
</script>

<div class="shape" aria-hidden="true" data-least={isLeast ? "" : undefined}>
  <span class="ceyx-skeleton title"></span>
  <span class="ceyx-skeleton value"></span>
  {#if !isLeast}
    <span class="ceyx-skeleton comparison"></span>
    <span class="ceyx-skeleton trend"></span>
  {/if}
</div>

<style>
  .shape {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-12);
    min-block-size: 0;
    padding: var(--space-16);
  }

  .shape[data-least] {
    padding: var(--space-12);
  }

  .title {
    inline-size: 45%;
    block-size: var(--space-12);
  }

  .value {
    inline-size: 70%;
    block-size: var(--space-32);
  }

  .comparison {
    inline-size: 60%;
    block-size: var(--space-16);
  }

  .trend {
    flex: 1;
    min-block-size: 0;
  }
</style>
