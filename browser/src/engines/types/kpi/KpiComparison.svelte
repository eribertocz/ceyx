<!--
  A comparison of a card (KPI-1.2 to KPI-1.4, KPI-1.10, KPI-1.24): its change with its sign, an arrow
  and the color of its direction, never the color alone (DSG-2.6); what it is compared with; and, in
  the place of a change it does not have, why.
-->
<script lang="ts">
  import RangedText from "../../panel/RangedText.svelte";
  import { Icon, type IconName } from "../../../icons";
  import type { ShownComparison, Way } from "./comparison";

  /** The properties of a comparison. */
  interface Properties {
    /** What it says. */
    comparison: Extract<ShownComparison, { readonly kind: "answered" }>;
  }

  const { comparison }: Properties = $props();

  /** The arrow of each way. */
  const ARROWS: Readonly<Record<Way, IconName>> = {
    up: "arrow-up-right",
    down: "arrow-down-right",
    other: "minus",
  };
</script>

<div class="kpi-comparison-comparison" aria-hidden="true">
  {#each comparison.changes as { way, tone, text, exact }, index (index)}
    {#if index === 0}
      <span
        class="kpi-comparison-change"
        data-tone={tone}
        data-exact={exact === undefined ? undefined : ""}
      >
        <Icon name={ARROWS[way]} size={16} />{text}
      </span>
    {:else}
      <span class="kpi-comparison-other" data-exact={exact === undefined ? undefined : ""}>
        {text}
      </span>
    {/if}
  {/each}
  {#if comparison.doubt?.kind === "in_progress"}
    <span class="kpi-comparison-open"><Icon name="clock" size={16} />{comparison.doubt.text}</span>
  {:else if comparison.doubt !== undefined}
    <span class="kpi-comparison-doubt">{comparison.doubt.text}</span>
  {/if}
  <span class="kpi-comparison-label" data-exact="">
    <bdi dir="auto"><RangedText text={comparison.name} ranges={comparison.ranges} /></bdi>
    {#if comparison.dates !== undefined}<span class="kpi-comparison-dates">
        {comparison.dates}
      </span>{/if}
    {#if comparison.value !== undefined}
      <span
        class="kpi-comparison-value"
        data-exact={comparison.value.exact === undefined ? undefined : ""}
      >
        {comparison.value.whole.text}
      </span>
    {/if}
  </span>
</div>
