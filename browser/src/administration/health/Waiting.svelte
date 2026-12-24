<!--
  A card of Health while it is first read (NAV-15.9): a skeleton in the shape its fields will have
  (DSG-6.3), the main figure and the lines, so that the cards under it stay where they are.
-->
<script lang="ts">
  import { SHAPES, type HealthCard } from "./view";

  /** The properties of the skeleton. */
  interface Properties {
    /** The card it stands for. */
    card: HealthCard;
  }

  const { card }: Properties = $props();

  const shape = $derived(SHAPES[card]);
</script>

{#if shape.hasFigure}
  <span class="ceyx-skeleton figure"></span>
{/if}
{#each Array.from({ length: shape.lines }, (_, index) => index) as index (index)}
  <span class="ceyx-skeleton line"></span>
{/each}

<style>
  .figure {
    inline-size: calc(var(--space-48) * 2);
    block-size: calc(var(--space-48) + var(--space-24));
  }

  .line {
    block-size: calc(var(--space-24) + var(--space-8));
  }
</style>
