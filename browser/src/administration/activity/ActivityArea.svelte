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
    Chip,
    EmptyState,
    ErrorState,
    ListWithColumns,
    LoadMore,
    Staged,
    Tile,
    afterPaint,
    catalogInUse,
    shownIn,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { ActivityRecordDocument } from "../../server_client/calls/index";
  import { FIRST_FILTERS, type ActivityFilters } from "../areas/activity.svelte";
  import AreaHead from "../areas/AreaHead.svelte";
  import type { AdministrationMemory } from "../areas/memory.svelte";
  import type { AdministrationPorts } from "../areas/ports";
  import { deviceTimeZone } from "../areas/range";
  import {
    actIcon,
    actText,
    doorText,
    objectText,
    outcomeLook,
    outcomeText,
  } from "../areas/records";
  import { countOf, momentsIn } from "../folders/dates";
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

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const moment = momentsIn(ports.formats);
  const memory = untrack(() => properties.memory);
  const timeZone = deviceTimeZone();
  let filters: ActivityFilters = $state(FIRST_FILTERS);
  let list = $state(listOf(FIRST_FILTERS));
  let heading: HTMLElement | undefined = $state();
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const when = { key: "when", header: "activity.when", width: "wide", hasFigures: true } as const;
  const columns = $derived(
    narrow
      ? [when]
      : [
          when,
          { key: "who" as const, header: "activity.who" as const },
          { key: "act" as const, header: "activity.act" as const },
          { key: "object" as const, header: "activity.object" as const },
          { key: "outcome" as const, header: "activity.outcome" as const },
          { key: "door" as const, header: "activity.door" as const, width: "narrow" as const },
        ],
  );

  onMount(() => {
    memory.people.restart();
    void list.load();
    // After the heading of the screen, which takes the focus once the screen is painted (NAV-6.2).
    return afterPaint(() => heading?.focus());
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

  /** Whether the name of who did `record` may still come. */
  function isAwaited({ actor }: ActivityRecordDocument): boolean {
    return actor.person !== undefined && memory.people.isAwaited(actor.person);
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-part">
  <AreaHead area="activity">
    <RangeActs range={filters.range} {timeZone} {ports} />
  </AreaHead>
  <Filters {filters} onFilter={filter} />
  {#if memory.person !== undefined}
    <div class="ceyx-acts person">
      <span class="ceyx-strong" tabindex="-1" bind:this={heading}>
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
  <Staged>
    {#if list.state === "failed" && list.failure !== undefined}
      <ErrorState
        cause={list.failure.cause}
        requestId={list.failure.requestId}
        onRetry={() => void list.load()}
      />
    {:else if list.state === "ready" && list.items.length === 0}
      <EmptyState place="list" icon="clock" cause="activity.empty" />
    {:else}
      <ListWithColumns
        label="admin.area.activity"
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
              <!-- The act stands after the name, which would move it when it comes (UXQ-1.2). -->
              <span class="ceyx-beside ceyx-second" class:awaited={isAwaited(record)}>
                <span>{whoText(record)}</span>
                <span>{textIn(catalog, actText(record.act))}</span>
              </span>
            </span>
          {:else if column === "when"}
            <span class="ceyx-text ceyx-strong">{moment(record.at)}</span>
          {:else if column === "who"}
            <span class="ceyx-text">{whoText(record)}</span>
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
  </Staged>
</div>

<style>
  .person {
    align-items: center;
  }

  .awaited {
    visibility: hidden;
  }
</style>
