<!--
  The trend of a card (KPI-1.20, KPI-2.1, KPI-2.3), from edge to edge of the panel: under the figures, or
  beside them in a wide and low card. Over it, only when the author asked, the words of its marks.
-->
<script lang="ts">
  import type { Writing } from "../../../design_layer";
  import type { Extent } from "../../own/sparkline";
  import MissingPart from "../../panel/MissingPart.svelte";
  import { wordsOf } from "./figures";
  import type { Arrangement, Slot } from "./fit";
  import KpiTrend from "./KpiTrend.svelte";
  import type { KpiOptions } from "./options";
  import type { ShownCard } from "./shown";

  /** The properties of the trend. */
  interface Properties {
    /** How the card is arranged; none before it was measured for the first time. */
    arrangement: Arrangement | undefined;
    /** The space around the parts of the card, which the trend crosses. */
    around: number;
    /** How the trend is drawn, and with which marks. */
    options: Pick<KpiOptions, "trendStyle" | "showsTrendMarks">;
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

  const { card, has, onRetry, writing, arrangement, around, options, extent }: Properties =
    $props();

  /** The lowest, the highest and the latest with their words; none when the values have nothing to tell apart. */
  const named = $derived.by(() => {
    if (!options.showsTrendMarks || card.trend?.kind !== "drawn") {
      return [];
    }
    const { points, marks } = card.trend;
    if (marks === undefined || marks.lowest === marks.highest) {
      return [];
    }
    const keys = [
      ["kpi.trend.lowest", marks.lowest],
      ["kpi.trend.highest", marks.highest],
      ["kpi.trend.last", marks.last],
    ] as const;
    return keys.flatMap(([key, at]) => {
      const mark = points[at]?.mark;
      return mark === undefined ? [] : [{ key, text: mark }];
    });
  });
</script>

{#if named.length > 0 && has("marks")}
  <div class="kpi-card-slot kpi-card-marks" data-slot="marks" aria-hidden="true">
    {#each named as { key, text } (key)}
      <span class="kpi-card-mark">{wordsOf(writing, key)} <strong>{text}</strong></span>
    {/each}
  </div>
{/if}
{#if card.trend?.kind === "drawn" && arrangement?.trend !== undefined && has("trend")}
  <KpiTrend
    trend={card.trend}
    title={card.title}
    box={arrangement.trend}
    {around}
    isBeside={arrangement.isWide}
    hasNames={arrangement.hasNames}
    style={options.trendStyle}
    {extent}
    marks={arrangement.marks}
    {writing}
  />
{/if}
{#if card.trend !== undefined && has("trend")}
  {#if card.trend.kind === "missing"}
    <div class="kpi-card-slot" data-slot="trend">
      <MissingPart part="panel.part.trend" failure={card.trend.failure} {onRetry} />
    </div>
  {:else if card.trend.marks === undefined}
    <p class="kpi-card-slot kpi-card-caption" data-slot="trend" aria-hidden="true">
      {card.trend.caption} · {wordsOf(writing, "kpi.no_value")}
    </p>
  {/if}
{/if}
