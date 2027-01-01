<!--
  What stands under the value of a card (KPI-1.2 to KPI-1.5, KPI-2.1): its status, a reference in
  another unit, its comparisons, its target, its secondary values and its ranking; in the place of one
  that failed, why (KPI-1.18).
-->
<script lang="ts">
  import type { Writing } from "../../../design_layer";
  import { Icon } from "../../../icons";
  import MissingPart from "../../panel/MissingPart.svelte";
  import { wordsOf } from "./figures";
  import type { Slot } from "./fit";
  import KpiComparison from "./KpiComparison.svelte";
  import KpiNamed from "./KpiNamed.svelte";
  import KpiTarget from "./KpiTarget.svelte";
  import type { ShownCard } from "./shown";

  /** The properties of the parts. */
  interface Properties {
    /** What the card says. */
    card: ShownCard;
    /** Whether a part of it is in the page. */
    has: (slot: Slot) => boolean;
    /** Asks again for what failed. */
    onRetry: () => void;
    /** How its figures are written. */
    writing: Writing;
  }

  const { card, has, onRetry, writing }: Properties = $props();
</script>

{#if card.status !== undefined && has("status")}
  <div class="kpi-card-slot" data-slot="status" aria-hidden="true">
    <span class="kpi-card-status kpi-card-pill" data-status={card.status.status}>
      <Icon name={card.status.icon} size={16} />
      <bdi dir="auto">{card.status.text}</bdi>
    </span>
  </div>
{/if}
{#if card.hasOtherUnit && has("other_unit")}
  <p class="kpi-card-slot kpi-card-unit" data-slot="other_unit" aria-hidden="true">
    <Icon name="circle-exclamation-point" size={16} />
    {wordsOf(writing, "kpi.other_unit")}
  </p>
{/if}
{#each card.comparisons as comparison, index (index)}
  {@const slot = `comparison_${String(index + 1)}` as Slot}
  {#if has(slot)}
    <div class="kpi-card-slot" data-slot={slot}>
      {#if comparison.kind === "missing"}
        <MissingPart part="panel.part.comparison" failure={comparison.failure} {onRetry} />
      {:else}
        <KpiComparison {comparison} />
      {/if}
    </div>
  {/if}
{/each}
{#if card.target !== undefined && has("target_bar")}
  <div class="kpi-card-slot kpi-card-apart" data-slot="target_bar">
    {#if card.target.kind === "missing"}
      <MissingPart part="panel.part.target" failure={card.target.failure} {onRetry} />
    {:else}
      <KpiTarget target={card.target} {writing} />
    {/if}
  </div>
{/if}
{#if card.secondary.length > 0 && has("secondary")}
  <div class="kpi-card-slot kpi-card-apart" data-slot="secondary">
    <KpiNamed figures={card.secondary} {writing} {onRetry} />
  </div>
{/if}
{#if card.ranking !== undefined && has("ranking")}
  <div class="kpi-card-slot kpi-card-apart" data-slot="ranking">
    {#if card.ranking.kind === "missing"}
      <MissingPart part="panel.part.ranking" failure={card.ranking.failure} {onRetry} />
    {:else}
      <KpiNamed figures={card.ranking.members} hasBars {writing} {onRetry} />
    {/if}
  </div>
{/if}
