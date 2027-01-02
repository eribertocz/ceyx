<!--
  The shape of a card while its figures are awaited (DSG-6.3, DSH-6.11): its title, its value, its
  comparison and its trend, in the places they will have; still, whatever the motion.
-->
<script lang="ts">
  import KpiLight from "./KpiLight.svelte";
  import type { Background } from "./options";
  import type { SizeClass } from "../../panel/size_class";

  /** The properties of the shape. */
  interface Properties {
    /** The size class of the panel. */
    sizeClass: SizeClass;
    /** The surface of the panel. */
    background: Background;
  }

  const { sizeClass, background }: Properties = $props();

  const isLeast = $derived(sizeClass === "very_small");
</script>

{#if background === "highlighted"}<KpiLight height={isLeast ? "100%" : "40%"} />{/if}
<div
  class="shape"
  aria-hidden="true"
  data-background={background}
  data-size={sizeClass}
  data-least={isLeast ? "" : undefined}
>
  <span class="ceyx-skeleton title"></span>
  <span class="ceyx-skeleton value"></span>
  {#if !isLeast}
    <span class="ceyx-skeleton comparison"></span>
    <span class="ceyx-skeleton trend"></span>
  {/if}
</div>

<style>
  .shape {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-12);
    min-block-size: 0;
    padding: var(--space-16);
  }

  .shape:is([data-size="large"], [data-size="medium"]) {
    padding: var(--space-24);
  }

  .shape[data-background="highlighted"] > span {
    background-color: color-mix(in srgb, var(--color-hero-text) 18%, transparent);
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

  /* Drawn as on a plain card (KPI-2.2): the system colors have no deep surface. */
  @media (forced-colors: active) {
    .shape[data-background="highlighted"] > span {
      background-color: GrayText;
    }
  }
</style>
