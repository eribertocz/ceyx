<!--
  The head of an area of Administration (NAV-15.2, NAV-21.9): its `h2`, which names the content,
  and what the area may do at its end.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { catalogInUse, textIn } from "../../base_components";
  import { AREA_TEXTS, type Area } from "./areas";

  /** The properties of the head of an area. */
  interface Properties {
    /** The area. */
    area: Area;
    /** What it may do, if anything. */
    children?: Snippet;
  }

  const { area, children }: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="ceyx-head">
  <h2 class="ceyx-heading" id="area-heading">{textIn(catalog, AREA_TEXTS[area])}</h2>
  {@render children?.()}
</div>
