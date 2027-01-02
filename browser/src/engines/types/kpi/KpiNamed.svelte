<!--
  Figures with a name in a card (KPI-2.1): its secondary values, or the first members of its ranking,
  each with a bar as long as its part of the longest. A name in one line is cut only when it does not
  fit, and its detail window has it whole; a figure never is.
-->
<script lang="ts">
  import type { Writing } from "../../../design_layer";
  import MissingPart from "../../panel/MissingPart.svelte";
  import { wordsOf } from "./figures";
  import type { ShownNamed } from "./shown";

  /** The properties of the figures. */
  interface Properties {
    /** The figures. */
    figures: readonly ShownNamed[];
    /** Whether they have bars. */
    hasBars?: boolean;
    /** How their figures are written. */
    writing: Writing;
    /** Asks again for one that did not answer. */
    onRetry: () => void;
  }

  const { figures, hasBars = false, writing, onRetry }: Properties = $props();
</script>

<div class="kpi-named-figures" data-bars={hasBars ? "" : undefined}>
  {#each figures as { name, figure, failure, part = 0 }, index (index)}
    {#if failure !== undefined}
      <MissingPart part="panel.part.secondary" {failure} {onRetry} />
    {:else}
      <div class="kpi-named-row" aria-hidden="true" data-exact="">
        <span class="kpi-named-name" data-may-cut><bdi dir="auto">{name}</bdi></span>
        <strong class="kpi-named-value">
          {figure === undefined ? `— ${wordsOf(writing, "kpi.no_value")}` : figure.whole.text}
        </strong>
        {#if hasBars}
          <span class="kpi-named-bar">
            <span style:inline-size={`${String(part * 100)}%`}></span>
          </span>
        {/if}
      </div>
    {/if}
  {/each}
</div>
