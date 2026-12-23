<!--
  The line that sums up Health (NAV-21.12): `admin.health.well` with `circle-check` when every state
  is good, else `admin.health.attention` with how many are not and the worst icon among them; under
  it when it was read, and beside it the Button `admin.health.refresh`.
-->
<script lang="ts">
  import { Button, Tile, catalogInUse, textIn } from "../../base_components";
  import { countOf, momentText } from "../folders/dates";
  import type { HealthReading } from "./reading.svelte";
  import { STATE_ICONS, summaryOf } from "./view";

  /** The properties of the line. */
  interface Properties {
    /** The reading of Health. */
    reading: HealthReading;
    /** The person's formats. */
    formats: string;
  }

  const { reading, formats }: Properties = $props();

  const catalog = catalogInUse();
  const summary = $derived(reading.health === undefined ? undefined : summaryOf(reading.health));
</script>

<div class="summary ceyx-panel" data-part="summary">
  {#if summary === undefined}
    <span class="ceyx-skeleton round"></span>
    <span class="words"><span class="ceyx-skeleton line"></span></span>
  {:else}
    <Tile icon={STATE_ICONS[summary.tone]} tone={summary.tone} size="large" shape="round" />
    <div class="words">
      <p class="ceyx-heading">
        {summary.count === 0
          ? textIn(catalog, "admin.health.well")
          : textIn(catalog, {
              key: "admin.health.attention",
              arguments: { count: countOf(summary.count, formats) },
            })}
      </p>
      <p class="ceyx-beside ceyx-second">
        <span>{textIn(catalog, "admin.health.checked_at")}</span>
        <span>{momentText(new Date(reading.readAt).toISOString(), formats)}</span>
      </p>
    </div>
  {/if}
  <Button
    text="admin.health.refresh"
    icon="refresh-cw"
    status={reading.reading ? "loading" : "enabled"}
    onActivate={() => void reading.load()}
  />
</div>

<style>
  .summary {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-24);
  }

  .words {
    flex: 1 1 calc(var(--space-48) * 4);
    min-inline-size: 0;
  }

  .round {
    flex: none;
    inline-size: calc(var(--space-48) + var(--space-8));
    block-size: calc(var(--space-48) + var(--space-8));
    border-radius: var(--radius-full);
  }

  .line {
    max-inline-size: calc(var(--space-48) * 4);
    block-size: var(--space-24);
  }
</style>
