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
    /** The person's formats. */
    formats: string;
  }

  const { health, formats }: Properties = $props();

  /** The columns: an identifier and the mark of a configuration that differs stand on one line. */
  const columns = $derived([
    { key: "name", header: "admin.health.server.name" },
    { key: "version", header: "admin.health.server.version", width: "narrow" },
    {
      key: "configuration",
      header: "admin.health.server.configuration",
      width: health.configurations_differ ? "widest" : "wide",
    },
    { key: "life", header: "admin.health.server.last_sign_of_life", hasFigures: true },
  ] as const);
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
  {#snippet cell(server: Server, column: Column, isAlone: boolean)}
    {#if column === "name"}
      <span class="ceyx-stack">
        <span class="ceyx-strong">{server.name}</span>
        {#if isAlone}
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
