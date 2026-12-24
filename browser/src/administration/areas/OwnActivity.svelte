<!--
  One's own activity at `/activity` (NAV-15.7, NAV-15.9): the `h1`
  `screen.activity`, with `activity.own.what` under it; the Select
  `activity.range`, the Select `activity.act` and the Segmented control `activity.outcome`; then a
  List with columns of the person's own records, newest first, with "Load more": when, act, on,
  outcome and from. With none, `activity.empty`. Under 640 px a row is the moment with the act under
  it. Opening it moves the focus to its `h1`.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    Chip,
    EmptyState,
    ErrorState,
    ListWithColumns,
    LoadMore,
    SegmentedControl,
    Select,
    Tile,
    catalogInUse,
    textIn,
    afterPaint,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { ActivityRecordDocument } from "../../server_client/calls/index";
  import { countOf, momentsIn } from "../folders/dates";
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
  import { actIcon, actText, doorText, objectText, outcomeLook, outcomeText } from "./records";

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
  const moment = momentsIn(ports.formats);
  const timeZone = deviceTimeZone();
  let filters: ActivityFilters = $state(FIRST_FILTERS);
  let list = $state(listOf(FIRST_FILTERS));
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const columns = $derived(
    narrow
      ? [{ key: "when" as const, header: "activity.when" as const, hasFigures: true }]
      : [
          {
            key: "when" as const,
            header: "activity.when" as const,
            width: "wide" as const,
            hasFigures: true,
          },
          { key: "act" as const, header: "activity.act" as const },
          { key: "object" as const, header: "activity.object" as const },
          { key: "outcome" as const, header: "activity.outcome" as const },
          { key: "door" as const, header: "activity.door" as const, width: "narrow" as const },
        ],
  );
  const RANGE_TEXTS = {
    today: "activity.range.today",
    "7_days": "activity.range.7_days",
    "31_days": "activity.range.31_days",
  } as const;

  onMount(() => {
    reload();
    // Once painted: before, the focus would lay the screen out in the task that draws it.
    return afterPaint(() => heading?.focus());
  });

  /** The list `next` filters, of the person of the session alone (NAV-21.13). */
  function listOf(next: ActivityFilters) {
    return ownActivity(ports.calls, next, { person: ports.self, now: ports.now, timeZone });
  }

  /** Reads the first page of the list again. */
  function reload(): void {
    void list.load();
  }

  /** Filters the list with `next`, reading its first page again. */
  function filter(next: ActivityFilters): void {
    filters = next;
    list = listOf(next);
    reload();
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-screen">
  <div class="ceyx-stack">
    <h1 class="ceyx-title" tabindex="-1" bind:this={heading}>
      {textIn(catalog, "screen.activity")}
    </h1>
    <p class="ceyx-muted">{textIn(catalog, "activity.own.what")}</p>
  </div>
  <div class="ceyx-filters">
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
    <EmptyState place="list" icon="clock" cause="activity.empty" />
  {:else}
    <ListWithColumns
      label="screen.activity"
      {columns}
      items={list.items}
      keyOf={(record: ActivityRecordDocument) => record.record_id}
      loading={list.state === "loading"}
    >
      {#snippet lead(record: ActivityRecordDocument)}<Tile icon={actIcon(record.act)} />{/snippet}
      {#snippet cell(record: ActivityRecordDocument, column: Column)}
        {#if column === "when" && narrow}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{moment(record.at)}</span>
            <span class="ceyx-second">{textIn(catalog, actText(record.act))}</span>
          </span>
        {:else if column === "when"}
          <span class="ceyx-text ceyx-strong">{moment(record.at)}</span>
        {:else if column === "act"}
          <span class="ceyx-text">{textIn(catalog, actText(record.act))}</span>
        {:else if column === "object"}
          {@const object = objectText(record)}
          {#if object !== undefined}
            <span class="ceyx-second">{textIn(catalog, object)}</span>
          {/if}
        {:else if column === "outcome"}
          <Chip text={outcomeText(record)} {...outcomeLook(record)} />
        {:else}
          <span class="ceyx-second">{textIn(catalog, doorText(record))}</span>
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
