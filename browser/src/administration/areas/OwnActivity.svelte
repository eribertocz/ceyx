<!--
  One's own activity at `/activity` (NAV-15.7, NAV-15.9): the `h1` `screen.activity`; the Select
  `activity.range`, the Select `activity.act` and the Segmented control `activity.outcome`; then a
  List with columns of the person's own records, newest first, with "Load more": when, act, on,
  outcome and from. With none, `activity.empty`. Under 640 px a row is the moment with the act under
  it. Opening it moves the focus to its `h1`.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    ErrorState,
    ListWithColumns,
    LoadMore,
    SegmentedControl,
    Select,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { ActivityRecordDocument } from "../../server_client/calls/index";
  import { countOf, momentText } from "../folders/dates";
  import { PAGE_SIZE } from "../folders/paged.svelte";
  import {
    FIRST_FILTERS,
    OFFERED_ACTS,
    chosenAct,
    chosenOutcome,
    chosenRange,
    ownActivity,
    type ActivityFilters,
  } from "./activity.svelte";
  import type { AdministrationPorts } from "./ports";
  import { RANGES, deviceTimeZone } from "./range";
  import { actText, doorText, objectText, outcomeText } from "./records";

  /** A column of the list. */
  type Column = "when" | "act" | "object" | "outcome" | "door";

  /** The properties of one's own activity. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: AdministrationPorts;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const timeZone = deviceTimeZone();
  let filters: ActivityFilters = $state(FIRST_FILTERS);
  let list = $state(ownActivity(ports.calls, FIRST_FILTERS, ports.now, timeZone));
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const columns = $derived(
    narrow
      ? [{ key: "when" as const, header: "activity.when" as const }]
      : [
          { key: "when" as const, header: "activity.when" as const },
          { key: "act" as const, header: "activity.act" as const },
          { key: "object" as const, header: "activity.object" as const },
          { key: "outcome" as const, header: "activity.outcome" as const },
          { key: "door" as const, header: "activity.door" as const },
        ],
  );
  const RANGE_TEXTS = {
    today: "activity.range.today",
    "7_days": "activity.range.7_days",
    "31_days": "activity.range.31_days",
  } as const;

  onMount(() => {
    heading?.focus();
    reload();
  });

  /** Reads the first page of the list again. */
  function reload(): void {
    void list.load();
  }

  /** Filters the list with `next`, reading its first page again. */
  function filter(next: ActivityFilters): void {
    filters = next;
    list = ownActivity(ports.calls, next, ports.now, timeZone);
    reload();
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen">
  <h1 class="title" tabindex="-1" bind:this={heading}>{textIn(catalog, "screen.activity")}</h1>
  <div class="filters">
    <Select
      label="activity.range"
      options={RANGES.map((range) => ({ value: range, text: RANGE_TEXTS[range] }))}
      value={filters.range}
      onChoose={(value) => filter({ ...filters, range: chosenRange(value, filters.range) })}
    />
    <Select
      label="activity.act"
      options={[
        { value: "all", text: "activity.act.all" },
        ...OFFERED_ACTS.map((act) => ({ value: act, text: actText(act) })),
      ]}
      value={filters.act}
      onChoose={(value) => filter({ ...filters, act: chosenAct(value) })}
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
      onChoose={(value) => filter({ ...filters, outcome: chosenOutcome(value) })}
    />
  </div>
  {#if list.state === "failed" && list.failure !== undefined}
    <ErrorState cause={list.failure.cause} requestId={list.failure.requestId} onRetry={reload} />
  {:else if list.state === "ready" && list.items.length === 0}
    <p class="line">{textIn(catalog, "activity.empty")}</p>
  {:else}
    <ListWithColumns
      label="screen.activity"
      {columns}
      items={list.items}
      keyOf={(record: ActivityRecordDocument) => record.record_id}
      loading={list.state === "loading"}
      empty={{ cause: "activity.empty", action: "common.retry", onAction: reload }}
    >
      {#snippet cell(record: ActivityRecordDocument, column: Column)}
        {#if column === "when"}
          <span class="stack">
            <span>{momentText(record.at, ports.formats)}</span>
            {#if narrow}<span class="under">{textIn(catalog, actText(record.act))}</span>{/if}
          </span>
        {:else if column === "act"}
          {textIn(catalog, actText(record.act))}
        {:else if column === "object"}
          {@const object = objectText(record)}
          {#if object !== undefined}{textIn(catalog, object)}{/if}
        {:else if column === "outcome"}
          {textIn(catalog, outcomeText(record))}
        {:else}
          {textIn(catalog, doorText(record))}
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if list.after !== undefined && list.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, ports.formats)}
        onLoad={async () => countOf(await list.more(), ports.formats)}
        announce={(words) => ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</div>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .title:focus {
    outline: none;
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-16);
  }

  .stack {
    display: flex;
    flex-direction: column;
  }

  .under,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }

  .under {
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>
