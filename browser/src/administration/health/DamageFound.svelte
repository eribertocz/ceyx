<!--
  The damage found (NAV-15.8, STO-11.6): its state by icon and text; the line of the last
  verification, absent when Health has none; and, when a read found some, a List with columns, found,
  where and finding, newest first. Under 640 px a row is the moment with where under it.
-->
<script lang="ts">
  import { ListWithColumns, catalogInUse, textIn } from "../../base_components";
  import type { HealthDocument } from "../../server_client/calls/administration";
  import { countOf, momentText } from "../folders/dates";
  import { nothingToDo } from "../folders/items";
  import State from "./State.svelte";
  import { damageState, type Damage } from "./view";

  /** A column of the list. */
  type Column = "found_at" | "sequence" | "finding";

  /** The properties of the damage found. */
  interface Properties {
    /** What was read. */
    health: HealthDocument;
    /** Whether a row is the moment with where under it (under 640 px). */
    narrow: boolean;
    /** The person's formats. */
    formats: string;
  }

  const { health, narrow, formats }: Properties = $props();

  /** The Empty state of the list, never drawn: the state says that no damage was found. */
  const EMPTY_STATE = {
    empty: { cause: "admin.health.no_damage", action: "common.retry", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  const found = { key: "found_at", header: "admin.health.damage.found_at" } as const;
  const columns = $derived(
    narrow
      ? [found]
      : [
          found,
          { key: "sequence" as const, header: "admin.health.damage.sequence" as const },
          { key: "finding" as const, header: "admin.health.damage.finding" as const },
        ],
  );
</script>

<State state={damageState(health)} />
{#if health.damaged !== undefined}
  <p class="line">
    {textIn(catalog, {
      key: "admin.health.damaged",
      arguments: { count: countOf(health.damaged, formats) },
    })}
  </p>
{/if}
{#if health.damage.length > 0}
  <ListWithColumns
    label="admin.health.damage"
    {columns}
    items={health.damage}
    keyOf={(damage: Damage) => `${damage.found_at} ${damage.sequence} ${damage.finding}`}
    {...EMPTY_STATE}
  >
    {#snippet cell(damage: Damage, column: Column)}
      {#if column === "found_at"}
        <span class="stack">
          <span>{momentText(damage.found_at, formats)}</span>
          {#if narrow}<span class="under short">{damage.sequence}</span>{/if}
        </span>
      {:else if column === "sequence"}
        <span class="short">{damage.sequence}</span>
      {:else}
        <span class="short">{damage.finding}</span>
      {/if}
    {/snippet}
  </ListWithColumns>
{/if}

<style>
  .stack {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .short {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .under {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .line {
    margin: 0;
  }
</style>
