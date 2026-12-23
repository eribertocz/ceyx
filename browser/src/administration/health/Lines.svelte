<!--
  The lines of a card of Health (NAV-15.8): the main figure over its text
  (NAV-21.12), then each other field with its text and its value.
-->
<script lang="ts">
  import { catalogInUse, shownIn, textIn } from "../../base_components";
  import type { HealthLine } from "./view";

  /** The properties of the lines. */
  interface Properties {
    /** The lines, in their order. */
    lines: readonly HealthLine[];
  }

  const { lines }: Properties = $props();

  const catalog = catalogInUse();
</script>

{#each lines.filter((line) => line.isFigure === true) as line (line.label)}
  <dl class="figure">
    <dt class="ceyx-second">{textIn(catalog, line.label)}</dt>
    <dd class="ceyx-figure">{shownIn(catalog, line.value)}</dd>
  </dl>
{/each}
<dl class="ceyx-lines">
  {#each lines.filter((line) => line.isFigure !== true) as line (line.label)}
    <div>
      <dt class="words ceyx-second">{textIn(catalog, line.label)}</dt>
      <dd class="value ceyx-strong ceyx-changing">{shownIn(catalog, line.value)}</dd>
    </div>
  {/each}
</dl>

<style>
  .figure {
    display: flex;
    flex-direction: column-reverse;
    margin: 0;
  }

  .value {
    margin: 0;
    text-align: end;
  }
</style>
