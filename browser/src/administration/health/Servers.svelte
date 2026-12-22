<!--
  The servers alive (NAV-15.8, ADM-2.4): a List with columns, name, version, configuration and last
  sign of life; a server whose configuration differs is marked, by icon and text. Under 640 px a
  row is the name with the version and the mark under it.
-->
<script lang="ts">
  import { ListWithColumns, catalogInUse, textIn } from "../../base_components";
  import type { HealthDocument } from "../../server_client/calls/administration";
  import { momentText } from "../folders/dates";
  import { nothingToDo } from "../folders/items";
  import State from "./State.svelte";
  import { differs, type Server } from "./view";

  /** A column of the list. */
  type Column = "name" | "version" | "configuration" | "life";

  /** The properties of the list. */
  interface Properties {
    /** What was read. */
    health: HealthDocument;
    /** Whether a row is the name with the version under it (under 640 px). */
    narrow: boolean;
    /** The person's formats. */
    formats: string;
  }

  const { health, narrow, formats }: Properties = $props();

  /** The Empty state of the list, never drawn: the server that answers is alive. */
  const EMPTY_STATE = {
    empty: { cause: "common.no_results", action: "common.retry", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  const name = { key: "name", header: "admin.health.server.name" } as const;
  const columns = $derived(
    narrow
      ? [name]
      : [
          name,
          { key: "version" as const, header: "admin.health.server.version" as const },
          { key: "configuration" as const, header: "admin.health.server.configuration" as const },
          { key: "life" as const, header: "admin.health.server.last_sign_of_life" as const },
        ],
  );
</script>

{#snippet mark(server: Server)}
  {#if differs(health, server)}
    <State state={{ tone: "warning", text: "admin.health.configuration_differs" }} small={narrow} />
  {/if}
{/snippet}

<ListWithColumns
  label="admin.health.servers"
  {columns}
  items={health.servers}
  keyOf={(server: Server) => server.name}
  {...EMPTY_STATE}
>
  {#snippet cell(server: Server, column: Column)}
    {#if column === "name"}
      <span class="stack">
        <span class="short">{server.name}</span>
        {#if narrow}
          <span class="under"><span>{server.version}</span>{@render mark(server)}</span>
        {/if}
      </span>
    {:else if column === "version"}
      {server.version}
    {:else if column === "configuration"}
      <span class="stack">
        <span class="short">{server.configuration}</span>
        {@render mark(server)}
      </span>
    {:else}
      {momentText(server.last_sign_of_life, formats)}
    {/if}
  {/snippet}
</ListWithColumns>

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
    display: flex;
    gap: var(--space-12);
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>
