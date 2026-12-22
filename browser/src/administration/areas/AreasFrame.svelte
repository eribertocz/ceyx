<!--
  The frame of the areas (NAV-15.2): inside the frame of the application, the `h1`
  `screen.administration`, then a `navigation` landmark named `admin.areas`: at 1 024 px or more a
  list of Links at the start side, one per area the person may see; under 1 024 px a Select of the
  same areas above the content, which changes the address. The open area has an `h2` with its
  name, then its content.
-->
<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  import { Link, Select, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import { AREA_TEXTS, areasHeld, chosenArea, type Area } from "./areas";
  import type { AdministrationPorts } from "./ports";

  /** The properties of the frame of the areas. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: AdministrationPorts;
    /** The area open. */
    area: Area;
    /** Its content. */
    children: Snippet;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  const wide = $derived(widthOf(viewportWidth) === "computer" || widthOf(viewportWidth) === "wide");
  const areas = $derived(areasHeld(properties.ports.areas));

  onMount(() => {
    heading?.focus();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="administration">
  <h1 class="title" tabindex="-1" bind:this={heading}>
    {textIn(catalog, "screen.administration")}
  </h1>
  <div class="body" data-wide={wide ? "" : undefined}>
    <nav class="areas" aria-label={textIn(catalog, "admin.areas")}>
      {#if wide}
        <ul class="links">
          {#each areas as area (area)}
            <li class="link">
              <Link
                text={AREA_TEXTS[area]}
                href={properties.ports.areaHref(area)}
                current={area === properties.area}
              />
            </li>
          {/each}
        </ul>
      {:else}
        <Select
          label="admin.areas"
          options={areas.map((area) => ({ value: area, text: AREA_TEXTS[area] }))}
          value={properties.area}
          onChoose={(value) =>
            properties.ports.open(
              properties.ports.areaHref(chosenArea(value, properties.ports.areas, properties.area)),
            )}
        />
      {/if}
    </nav>
    <section class="area" aria-labelledby="area-heading">
      <h2 class="heading" id="area-heading">{textIn(catalog, AREA_TEXTS[properties.area])}</h2>
      {@render properties.children()}
    </section>
  </div>
</div>

<style>
  .administration {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .title:focus {
    outline: none;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .body[data-wide] {
    flex-direction: row;
    gap: var(--space-24);
  }

  .areas {
    flex: none;
  }

  .body[data-wide] .areas {
    inline-size: var(--frame-bar-expanded);
  }

  .links {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .area {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .heading {
    margin: 0;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }
</style>
