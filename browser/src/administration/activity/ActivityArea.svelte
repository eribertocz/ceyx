<!--
  The area Activity of Administration (NAV-15.6, NAV-15.9, ADM-3.11): the filters, the Buttons that
  verify and download the range, the line of the person whose activity is shown, and a List with
  columns of the records, newest first, with "Load more": when, who, act, on, outcome and from.
  With none, `activity.empty`. Under 640 px a row is the moment with who and the act under it.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import {
    Button,
    ErrorState,
    ListWithColumns,
    LoadMore,
    catalogInUse,
    shownIn,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { ActivityRecordDocument } from "../../server_client/calls/index";
  import { FIRST_FILTERS, type ActivityFilters } from "../areas/activity.svelte";
  import type { AdministrationMemory } from "../areas/memory.svelte";
  import type { AdministrationPorts } from "../areas/ports";
  import { deviceTimeZone } from "../areas/range";
  import { actText, doorText, objectText, outcomeText } from "../areas/records";
  import { countOf, momentText } from "../folders/dates";
  import { nothingToDo } from "../folders/items";
  import { PAGE_SIZE } from "../folders/paged.svelte";
  import { focusBeside } from "../people/focus";
  import { personText } from "../people/person";
  import Filters from "./Filters.svelte";
  import { activityLog, whoOf } from "./log.svelte";
  import RangeActs from "./RangeActs.svelte";

  /** A column of the list. */
  type Column = "when" | "who" | "act" | "object" | "outcome" | "door";

  /** The properties of the area Activity. */
  interface Properties {
    /** What the area is drawn with. */
    ports: AdministrationPorts;
    /** The memory of Administration. */
    memory: AdministrationMemory;
  }

  const properties: Properties = $props();

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: { cause: "activity.empty", action: "common.retry", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const memory = untrack(() => properties.memory);
  const timeZone = deviceTimeZone();
  let filters: ActivityFilters = $state(FIRST_FILTERS);
  let list = $state(listOf(FIRST_FILTERS));
  let heading: HTMLElement | undefined = $state();
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const when = { key: "when", header: "activity.when" } as const;
  const columns = $derived(
    narrow
      ? [when]
      : [
          when,
          { key: "who" as const, header: "activity.who" as const },
          { key: "act" as const, header: "activity.act" as const },
          { key: "object" as const, header: "activity.object" as const },
          { key: "outcome" as const, header: "activity.outcome" as const },
          { key: "door" as const, header: "activity.door" as const },
        ],
  );

  onMount(() => {
    memory.people.restart();
    heading?.focus();
    void list.load();
  });

  /** The list `next` filters, of the person of the memory or of everyone. */
  function listOf(next: ActivityFilters) {
    const reading = { filters: next, person: memory.person?.id, now: ports.now, timeZone };
    return activityLog(ports.calls, reading, memory.people);
  }

  /** Filters the list with `next`, reading its first page again. */
  function filter(next: ActivityFilters): void {
    filters = next;
    list = listOf(next);
    void list.load();
  }

  /** Shows everyone's records again; the focus goes on beside the line, which leaves (DSG-5.8). */
  async function clearPerson(line: Element | null | undefined): Promise<void> {
    const next = focusBeside(line);
    memory.person = undefined;
    filter(filters);
    await tick();
    next?.focus();
  }

  /** Who did `record`, as text; nothing while their name is not known. */
  function whoText(record: ActivityRecordDocument): string {
    const who = whoOf(record, memory.people);
    return who === undefined ? "" : shownIn(catalog, who);
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="area">
  <Filters {filters} onFilter={filter} />
  <RangeActs range={filters.range} {timeZone} {ports} />
  {#if memory.person !== undefined}
    <div class="person">
      <span class="of" tabindex="-1" bind:this={heading}>
        {textIn(catalog, {
          key: "activity.person",
          arguments: { name: personText(memory.person) },
        })}
      </span>
      <Button
        text="activity.person.clear"
        onActivate={() => void clearPerson(heading?.parentElement)}
      />
    </div>
  {/if}
  {#if list.state === "failed" && list.failure !== undefined}
    <ErrorState
      cause={list.failure.cause}
      requestId={list.failure.requestId}
      onRetry={() => void list.load()}
    />
  {:else if list.state === "ready" && list.items.length === 0}
    <p class="line">{textIn(catalog, "activity.empty")}</p>
  {:else}
    <ListWithColumns
      label="admin.area.activity"
      {columns}
      items={list.items}
      keyOf={(record: ActivityRecordDocument) => record.record_id}
      loading={list.state === "loading"}
      {...EMPTY_STATE}
    >
      {#snippet cell(record: ActivityRecordDocument, column: Column)}
        {#if column === "when"}
          <span class="stack">
            <span>{momentText(record.at, ports.formats)}</span>
            {#if narrow}
              <span class="under">
                <span class="short">{whoText(record)}</span>
                <span class="short">{textIn(catalog, actText(record.act))}</span>
              </span>
            {/if}
          </span>
        {:else if column === "who"}
          <span class="short">{whoText(record)}</span>
        {:else if column === "act"}
          <span class="short">{textIn(catalog, actText(record.act))}</span>
        {:else if column === "object"}
          {@const object = objectText(record)}
          {#if object !== undefined}<span class="short">{textIn(catalog, object)}</span>{/if}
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
  .area {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .person {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-12);
  }

  .of:focus {
    outline: none;
  }

  .stack {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .short {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .under,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }

  .under {
    display: flex;
    gap: var(--space-12);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>
