<!--
  The company in a bar of the frame (ADM-10.3, NAV-21.1): its logo inside a box of `logo.width` ×
  `logo.height`, keeping its proportion, with the company name as its text alternative; without a
  logo the name as text; without a name, the mark of Ceyx and "Ceyx". On the bar at the side a logo
  made for a light surface stands on a plate of `surface`. Where the bar is contracted, the logo
  when it fits in it, else the mark of Ceyx, whose accessible name and tooltip are the name.
-->
<script lang="ts">
  import { Tooltip, catalogInUse, textIn } from "../../base_components";
  import type { BrandMark, MarkSurface } from "./brand";
  import Mark from "./Mark.svelte";

  /** The properties of the logo. */
  interface Properties {
    /** What stands for the company. */
    brand: BrandMark;
    /** The surface it is on, which the mark of Ceyx follows (IDY-1.4). */
    surface: MarkSurface;
    /** Whether the logo stands on a plate of `surface`. */
    isOnPlate?: boolean;
    /** Whether the bar is contracted. */
    isCollapsed?: boolean;
  }

  const { brand, surface, isOnPlate = false, isCollapsed = false }: Properties = $props();

  const catalog = catalogInUse();
  const product = $derived(textIn(catalog, "frame.product_name"));
  const name = $derived(brand.kind === "product" ? product : (brand.name ?? product));
  let naturalWidth = $state(0);
  let naturalHeight = $state(0);
  /** Whether the logo, once loaded, fits in the contracted bar: it is no wider than it is high. */
  const fits = $derived(naturalWidth > 0 && naturalWidth <= naturalHeight);
</script>

{#snippet logo(address: string)}
  <span class="box" class:ceyx-plate={isOnPlate} class:collapsed={isCollapsed}>
    <img class="image" src={address} alt={name} />
  </span>
{/snippet}

<span class="logo" data-collapsed={isCollapsed ? "" : undefined}>
  {#if isCollapsed && !fits}
    <Tooltip text={{ content: name }} joining="names" side="beside">
      {#snippet trigger()}<Mark {name} {surface} />{/snippet}
    </Tooltip>
    {#if brand.kind === "logo"}
      <img class="ceyx-hidden" src={brand.address} alt="" bind:naturalWidth bind:naturalHeight />
    {/if}
  {:else if brand.kind === "logo"}
    {@render logo(brand.address)}
  {:else if brand.kind === "name"}
    <span class="name ceyx-heading">{brand.name}</span>
  {:else}
    <Mark {surface} />
    <span class="name ceyx-heading">{product}</span>
  {/if}
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: center;
    gap: var(--space-12);
    min-inline-size: 0;
    min-block-size: var(--row-comfortable);
  }

  /* The mark stands on the center line of the icons under it. */
  .logo[data-collapsed] {
    justify-content: center;
    inline-size: calc(var(--space-32) + var(--space-4));
  }

  .box {
    display: inline-flex;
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
  }
</style>
