<!--
  The filters of the activity log (NAV-15.6): the Select `activity.range`, the Select
  `activity.act` and the Segmented control `activity.outcome`.
-->
<script lang="ts">
  import { SegmentedControl, Select } from "../../base_components";
  import {
    OFFERED_ACTS,
    chosenAct,
    chosenOutcome,
    chosenRange,
    type ActivityFilters,
  } from "../areas/activity.svelte";
  import type { TextKey } from "../../texts";
  import { RANGES, type ActivityRange } from "../areas/range";
  import { actText } from "../areas/records";

  /** The properties of the filters. */
  interface Properties {
    /** The filters. */
    filters: ActivityFilters;
    /** What is done when one of them changes. */
    onFilter: (filters: ActivityFilters) => void;
  }

  const { filters, onFilter }: Properties = $props();

  /** The text of each range. */
  const RANGE_TEXTS: Readonly<Record<ActivityRange, TextKey>> = {
    today: "activity.range.today",
    "7_days": "activity.range.7_days",
    "31_days": "activity.range.31_days",
  };
</script>

<div class="filters">
  <Select
    label="activity.range"
    options={RANGES.map((range) => ({ value: range, text: RANGE_TEXTS[range] }))}
    value={filters.range}
    onChoose={(value) => onFilter({ ...filters, range: chosenRange(value, filters.range) })}
  />
  <Select
    label="activity.act"
    options={[
      { value: "all", text: "activity.act.all" },
      ...OFFERED_ACTS.map((act) => ({ value: act, text: actText(act) })),
    ]}
    value={filters.act}
    onChoose={(value) => onFilter({ ...filters, act: chosenAct(value) })}
  />
  <SegmentedControl
    label="activity.outcome"
    options={[
      { value: "all", text: "activity.outcome.all" },
      { value: "done", text: "activity.outcome.done" },
      { value: "refused", text: "activity.outcome.refused" },
      { value: "failed", text: "activity.outcome.failed" },
    ]}
    value={filters.outcome}
    onChoose={(value) => onFilter({ ...filters, outcome: chosenOutcome(value) })}
  />
</div>

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-16);
  }
</style>
