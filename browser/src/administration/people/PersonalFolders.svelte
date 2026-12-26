<!--
  The personal folders of the area People (NAV-15.4, ROL-8.3): the section
  `admin.people.personal_folders`, a List with columns with the owner, when it was last used and
  the mark `admin.people.unused`, the unused first; each with the menu item `admin.people.reassign`.
  With none, `admin.people.personal_folders.empty`. Under 640 px a row is the owner with when it was
  last used under it.
-->
<script lang="ts">
  import {
    Chip,
    EmptyState,
    ErrorState,
    ListWithColumns,
    LoadMore,
    MenuButton,
    Tile,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { FolderPorts } from "../folders/ports";
  import { countOf } from "../folders/dates";
  import { PAGE_SIZE, type PagedList } from "../folders/paged.svelte";
  import Issuer from "../folders/Issuer.svelte";
  import { folderKey } from "./menu";
  import { daysIn, personText, type PersonalFolder } from "./person";

  /** A column of the list. */
  type Column = "owner" | "last_used";

  /** The properties of the section. */
  interface Properties {
    /** The personal folders, read in pages. */
    list: PagedList<PersonalFolder>;
    /** Whether a row is the owner with the day under it (under 640 px). */
    narrow: boolean;
    /** What the area is drawn with. */
    ports: FolderPorts;
    /** What `admin.people.reassign` does. */
    onReassign: (folder: PersonalFolder) => void;
  }

  const properties: Properties = $props();

  /** The width under which the day and the mark take a line each, in CSS px. */
  const NARROWEST = 360;

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  const formats = $derived(properties.ports.formats);
  const day = $derived(daysIn(formats));
  const columns = $derived([
    { key: "owner" as const, header: "admin.people.owner" as const },
    ...(properties.narrow
      ? []
      : [
          {
            key: "last_used" as const,
            header: "admin.people.last_used" as const,
            hasFigures: true,
          },
        ]),
  ]);

  /** The lines of a row on a phone: the name, whose person it is, the day and the mark. */
  const lines = $derived.by(() => {
    if (!properties.narrow) {
      return 2;
    }
    const isNarrowest = viewportWidth < NARROWEST;
    return (properties.ports.severalIssuers ? 3 : 2) + (isNarrowest ? 1 : 0);
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

{#snippet lastUsed(folder: PersonalFolder)}
  <span class="ceyx-beside">
    <span class="ceyx-second">{day(folder.last_used)}</span>
    {#if folder.unused}
      <Chip text="admin.people.unused" icon="triangle-exclamation-point" tone="warning" />
    {/if}
  </span>
{/snippet}

<div class="ceyx-part">
  <h3 class="ceyx-heading">{textIn(catalog, "admin.people.personal_folders")}</h3>
  {#if properties.list.state === "failed" && properties.list.failure !== undefined}
    <ErrorState
      cause={properties.list.failure.cause}
      requestId={properties.list.failure.requestId}
      onRetry={() => void properties.list.load()}
    />
  {:else if properties.list.state === "ready" && properties.list.items.length === 0}
    <EmptyState place="list" icon="folder-lock" cause="admin.people.personal_folders.empty" />
  {:else}
    <ListWithColumns
      label="admin.people.personal_folders"
      {columns}
      items={properties.list.items}
      keyOf={folderKey}
      loading={properties.list.state === "loading"}
      {lines}
    >
      {#snippet lead()}<Tile icon="folder-lock" tone="folder" />{/snippet}
      {#snippet acts(folder: PersonalFolder)}
        <MenuButton
          text={{ key: "admin.people.menu", arguments: { name: personText(folder.owner) } }}
          icon="ellipsis"
          look="quiet"
          acts={[{ value: "reassign", text: "admin.people.reassign", icon: "folder-output" }]}
          onAct={() => properties.onReassign(folder)}
        />
      {/snippet}
      {#snippet cell(folder: PersonalFolder, column: Column)}
        {#if column === "owner"}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{personText(folder.owner)}</span>
            <Issuer id={folder.owner.id} ports={properties.ports} />
            {#if properties.narrow}{@render lastUsed(folder)}{/if}
          </span>
        {:else}
          {@render lastUsed(folder)}
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if properties.list.after !== undefined && properties.list.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, formats)}
        onLoad={async () => countOf(await properties.list.more(), formats)}
        announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</div>
