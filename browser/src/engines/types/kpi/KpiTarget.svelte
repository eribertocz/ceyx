<!--
  The target of a card (KPI-1.2, KPI-1.5, KPI-1.21, KPI-2.1): the percentage of it the value is, the
  target itself, or that it has no value (KPI-1.7), a bar as full as that, whether it is a constant of the author, and the dates it covers
  when its period is in progress.
-->
<script lang="ts">
  import type { Writing } from "../../../design_layer";
  import { wordsOf } from "./figures";
  import type { MissingPart, ShownCard } from "./shown";
  import { targetText } from "./target";

  /** The properties of the target. */
  interface Properties {
    /** What it says. */
    target: Exclude<NonNullable<ShownCard["target"]>, MissingPart>;
    /** How its figures are written. */
    writing: Writing;
  }

  const { target, writing }: Properties = $props();
</script>

{#snippet drawn(target: Extract<Properties["target"], { readonly kind: "drawn" }>)}
  <div class="kpi-target-words">
    <strong class="kpi-target-percentage" data-exact={target.exact === undefined ? undefined : ""}>
      {target.percentage === undefined ? target.doubt : targetText(target.percentage, writing)}
    </strong>
    <span class="kpi-target-value" data-exact={target.value.exact === undefined ? undefined : ""}>
      {target.value.whole.text}
    </span>
    {#if target.inProgress !== undefined}
      <span>{wordsOf(writing, "kpi.in_progress")}</span><span>{target.inProgress}</span>
    {/if}
    {#if target.isOfAuthor}<span>{wordsOf(writing, "kpi.target.author")}</span>{/if}
  </div>
  <span class="kpi-target-bar">
    <span style:inline-size={`${String(target.part * 100)}%`}></span>
  </span>
{/snippet}

<div class="kpi-target-target" aria-hidden="true">
  {#if target.kind === "drawn"}
    {@render drawn(target)}
  {:else}
    <div class="kpi-target-words">
      <span>{wordsOf(writing, "kpi.vs.target")}</span>
      <strong class="kpi-target-percentage">—</strong>
      <span>{wordsOf(writing, "kpi.no_value")}</span>
    </div>
  {/if}
</div>
