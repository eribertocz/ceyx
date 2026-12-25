<!--
  The servers alive (NAV-15.8, ADM-2.4): how many, as a main figure (NAV-21.12); then a List with
  columns, name, version, configuration and last
  sign of life; a server whose configuration differs is marked, by icon and text. Under 640 px a
  row is the name with the version and the mark under it.
-->
<script lang="ts">
  import { Identifier, ListWithColumns } from "../../base_components";
  import type { HealthDocument } from "../../server_client/calls/administration";
  import { countOf, momentText } from "../folders/dates";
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

  const name = { key: "name", header: "admin.health.server.name" } as const;
  const columns = $derived(
    narrow
      ? [name]
      : [
          name,
          {
            key: "version" as const,
            header: "admin.health.server.version" as const,
            width: "narrow" as const,
          },
          {
            key: "configuration" as const,
            header: "admin.health.server.configuration" as const,
            width: "wide" as const,
          },
          {
            key: "life" as const,
            header: "admin.health.server.last_sign_of_life" as const,
            hasFigures: true,
          },
        ],
  );
</script>

{#snippet mark(server: Server)}
  {#if differs(health, server)}
    <State state={{ tone: "warning", text: "admin.health.configuration_differs" }} />
  {/if}
{/snippet}

<p class="ceyx-figure">{countOf(health.servers.length, formats).shown}</p>
<ListWithColumns
  label="admin.health.servers"
  look="inside"
  {columns}
  items={health.servers}
  keyOf={(server: Server) => server.name}
>
  {#snippet cell(server: Server, column: Column)}
    {#if column === "name"}
      <span class="ceyx-stack">
        <span class="ceyx-strong">{server.name}</span>
        {#if narrow}
          <span class="ceyx-beside ceyx-second">
            <span>{server.version}</span>{@render mark(server)}
          </span>
        {/if}
      </span>
    {:else if column === "version"}
      <span class="ceyx-second">{server.version}</span>
    {:else if column === "configuration"}
      <span class="ceyx-beside">
        <Identifier value={server.configuration} />
        {@render mark(server)}
      </span>
    {:else}
      <span class="ceyx-second">{momentText(server.last_sign_of_life, formats)}</span>
    {/if}
  {/snippet}
</ListWithColumns>
