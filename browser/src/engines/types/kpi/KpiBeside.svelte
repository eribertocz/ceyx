<!--
  The trend of a card with what it covers and the words of its marks, its secondary values and its
  ranking (KPI-1.20, KPI-2.1): what a wide card has in its second column.
-->
<script lang="ts">
  import type { Writing } from "../../../design_layer";
  import type { Extent } from "../../own/sparkline";
  import MissingPart from "../../panel/MissingPart.svelte";
  import { wordsOf } from "./figures";
  import type { Arrangement, Slot } from "./fit";
  import KpiNamed from "./KpiNamed.svelte";
  import KpiTrend from "./KpiTrend.svelte";
  import type { TrendStyle } from "./options";
  import type { ShownCard } from "./shown";

  /** The properties of the parts. */
  interface Properties {
    /** How the card is arranged; none before it was measured for the first time. */
    arrangement: Arrangement | undefined;
    /** How the trend is drawn. */
    trendStyle: TrendStyle;
    /** The scale of the trend, when it shares it. */
    extent: Extent | undefined;
    /** What the card says. */
    card: ShownCard;
    /** Whether a part of it is in the page. */
    has: (slot: Slot) => boolean;
    /** Asks again for what failed. */
    onRetry: () => void;
    /** How its figures are written. */
    writing: Writing;
  }

  const { card, has, onRetry, writing, arrangement, trendStyle, extent }: Properties = $props();

  /** The marks of the trend with their words, each once: a value may be two of them. */
  const named = $derived.by(() => {
    if (card.trend?.kind !== "drawn" || card.trend.marks === undefined) {
      return [];
    }
    const { points, marks } = card.trend;
    const keys = [
      ["kpi.trend.lowest", marks.lowest],
      ["kpi.trend.highest", marks.highest],
      ["kpi.trend.last", marks.last],
    ] as const;
    // Values that are all equal, or one alone, have nothing to tell apart.
    if (marks.lowest === marks.highest) {
      return [];
    }
    return keys.flatMap(([key, at]) => {
      const mark = points[at]?.mark;
      return mark === undefined ? [] : [{ key, text: mark }];
    });
  });
</script>

{#if card.trend?.kind === "drawn" && arrangement?.trend !== undefined && has("trend")}
  <KpiTrend
    trend={card.trend}
    title={card.title}
    box={arrangement.trend}
    style={trendStyle}
    {extent}
    marks={arrangement.marks}
    {writing}
  />
{/if}
{#if card.trend !== undefined && has("trend")}
  <div class="kpi-card-slot kpi-card-caption" data-slot="trend">
    {#if card.trend.kind === "missing"}
      <MissingPart part="panel.part.trend" failure={card.trend.failure} {onRetry} />
    {:else}
      <span aria-hidden="true">
        {card.trend.caption}
        {#if card.trend.marks === undefined}· {wordsOf(writing, "kpi.no_value")}{/if}
      </span>
    {/if}
  </div>
{/if}
{#if named.length > 0 && has("marks")}
  <div class="kpi-card-slot kpi-card-marks" data-slot="marks" aria-hidden="true">
    {#each named as { key, text } (key)}
      <span class="kpi-card-mark">{wordsOf(writing, key)} <strong>{text}</strong></span>
    {/each}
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
