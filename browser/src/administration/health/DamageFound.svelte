<!--
  The damage found (NAV-15.8, STO-11.6), under its state: the line of the last
  verification, absent when Health has none; and, when a read found some, a List with columns, found,
  where and finding, newest first. Under 640 px a row is the moment with where under it.
-->
<script lang="ts">
  import { ListWithColumns, catalogInUse, textIn } from "../../base_components";
  import type { HealthDocument } from "../../server_client/calls/administration";
  import { countOf, momentText } from "../folders/dates";
  import type { Damage } from "./view";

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

  const catalog = catalogInUse();
  const found = {
    key: "found_at",
    header: "admin.health.damage.found_at",
    hasFigures: true,
  } as const;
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

{#if health.damaged !== undefined}
  <p class="ceyx-text">
    {textIn(catalog, {
      key: "admin.health.damaged",
      arguments: { count: countOf(health.damaged, formats) },
    })}
  </p>
{/if}
{#if health.damage.length > 0}
  <ListWithColumns
    label="admin.health.damage"
    look="inside"
    {columns}
    items={health.damage}
    keyOf={(damage: Damage) => `${damage.found_at} ${damage.sequence} ${damage.finding}`}
  >
    {#snippet cell(damage: Damage, column: Column)}
      {#if column === "found_at"}
        <span class="ceyx-stack">
          <span class="ceyx-strong">{momentText(damage.found_at, formats)}</span>
          {#if narrow}<span class="ceyx-second">{damage.sequence}</span>{/if}
        </span>
      {:else}
        <span class="ceyx-second">{column === "sequence" ? damage.sequence : damage.finding}</span>
      {/if}
    {/snippet}
  </ListWithColumns>
{/if}
