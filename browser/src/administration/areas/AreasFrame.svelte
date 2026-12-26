<!--
  The frame of the areas (NAV-15.2, NAV-21.9): inside the frame of the application, the `h1`
  `screen.administration`, then the areas the person may see as tabs over the content, in the
  landmark `admin.areas`; then the open area, named by its `h2`. When the open area changes, only
  its content comes in: the tabs stay, and their mark slides (UXQ-5.1).
-->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  import { Staged, Tabs, catalogInUse, screenArrives, textIn } from "../../base_components";
  import { AREA_TEXTS, areasHeld, type Area } from "./areas";
  import type { AdministrationPorts } from "./ports";

  /** The properties of the frame of the areas. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: AdministrationPorts;
    /** The area open. */
    area: Area;
    /** The area whose content is drawn. */
    drawn: Area;
    /** Its content. */
    children: Snippet;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const areas = $derived(areasHeld(properties.ports.areas));
  let isFirst = true;
  /** The area the screen opened with. */
  const first = untrack(() => properties.drawn);

  /** The content of an area opened after the first comes in. */
  function arrives(content: HTMLElement): void {
    if (!isFirst) {
      screenArrives(content);
    }
    isFirst = false;
  }
</script>

<div class="ceyx-screen">
  <h1 class="ceyx-title" tabindex="-1">{textIn(catalog, "screen.administration")}</h1>
  <Tabs
    label="admin.areas"
    tabs={areas.map((area) => ({ href: properties.ports.areaHref(area), text: AREA_TEXTS[area] }))}
    open={properties.ports.areaHref(properties.area)}
  />
  {#key properties.drawn}
    <section aria-labelledby="area-heading" use:arrives>
      <!-- Opened with the screen, the area comes after its frame; opened by a tab, it is drawn at once. -->
      <Staged after={properties.drawn === first ? 1 : 0}>{@render properties.children()}</Staged>
    </section>
  {/key}
</div>

<style>
  section {
    min-inline-size: 0;
  }
</style>
