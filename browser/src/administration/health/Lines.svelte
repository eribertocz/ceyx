<!--
  The lines of a card of Health (NAV-15.8): each field with its text and its value.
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

<dl class="lines">
  {#each lines as line (line.label)}
    <div class="line">
      <dt class="label">{textIn(catalog, line.label)}</dt>
      <dd class="value">{shownIn(catalog, line.value)}</dd>
    </div>
  {/each}
</dl>

<style>
  .lines {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    margin: 0;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    column-gap: var(--space-16);
  }

  .label {
    color: var(--color-text-muted);
  }

  .value {
    margin: 0;
    font-variant-numeric: tabular-nums;
  }
</style>
