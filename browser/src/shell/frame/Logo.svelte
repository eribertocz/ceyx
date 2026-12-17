<!--
  The company in the header of the frame (ADM-10.3): its logo inside a box of `logo.width` ×
  `logo.height`, keeping its proportion, with the company name as its text alternative; without a
  logo the name as text; without a name, "Ceyx".
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import type { BrandMark } from "./brand";

  /** The properties of the logo. */
  interface Properties {
    /** What stands for the company. */
    brand: BrandMark;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const product = $derived(textIn(catalog, "frame.product_name"));
</script>

<span class="logo">
  {#if properties.brand.kind === "logo"}
    <img class="image" src={properties.brand.address} alt={properties.brand.name ?? product} />
  {:else if properties.brand.kind === "name"}
    <span class="name">{properties.brand.name}</span>
  {:else}
    <span class="name">{product}</span>
  {/if}
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: center;
    max-inline-size: var(--logo-width);
    min-block-size: var(--logo-height);
  }

  .image {
    display: block;
    inline-size: auto;
    block-size: auto;
    max-inline-size: var(--logo-width);
    max-block-size: var(--logo-height);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }
</style>
