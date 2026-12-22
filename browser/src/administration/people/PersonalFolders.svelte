<!--
  The personal folders of the area People (NAV-15.4, ROL-8.3): the section
  `admin.people.personal_folders`, a List with columns with the owner, when it was last used and
  the mark `admin.people.unused`, the unused first; each with the menu item `admin.people.reassign`.
  With none, `admin.people.personal_folders.empty`. Under 640 px a row is the owner with when it was
  last used under it.
-->
<script lang="ts">
  import {
    ErrorState,
    ListWithColumns,
    LoadMore,
    MenuButton,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { FolderPorts } from "../folders/ports";
  import { countOf } from "../folders/dates";
  import { nothingToDo } from "../folders/items";
  import { PAGE_SIZE, type PagedList } from "../folders/paged.svelte";
  import { folderKey } from "./menu";
  import { dayText, personText, type PersonalFolder } from "./person";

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

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: {
      cause: "admin.people.personal_folders.empty",
      action: "common.retry",
      onAction: nothingToDo,
    },
  } as const;

  const catalog = catalogInUse();
  const formats = $derived(properties.ports.formats);
  const columns = $derived([
    { key: "owner" as const, header: "admin.people.owner" as const },
    ...(properties.narrow
      ? []
      : [{ key: "last_used" as const, header: "admin.people.last_used" as const }]),
  ]);
</script>

{#snippet lastUsed(folder: PersonalFolder)}
  <span class="used">
    <span>{dayText(folder.last_used, formats)}</span>
    {#if folder.unused}<span class="unused">{textIn(catalog, "admin.people.unused")}</span>{/if}
  </span>
{/snippet}

<div class="section">
  <h3 class="heading">{textIn(catalog, "admin.people.personal_folders")}</h3>
  {#if properties.list.state === "failed" && properties.list.failure !== undefined}
    <ErrorState
      cause={properties.list.failure.cause}
      requestId={properties.list.failure.requestId}
      onRetry={() => void properties.list.load()}
    />
  {:else if properties.list.state === "ready" && properties.list.items.length === 0}
    <p class="line">{textIn(catalog, "admin.people.personal_folders.empty")}</p>
  {:else}
    <ListWithColumns
      label="admin.people.personal_folders"
      {columns}
      items={properties.list.items}
      keyOf={folderKey}
      loading={properties.list.state === "loading"}
      {...EMPTY_STATE}
    >
      {#snippet cell(folder: PersonalFolder, column: Column)}
        {#if column === "owner"}
          {@const name = personText(folder.owner)}
          <span class="name" data-row={folderKey(folder)}>
            <span class="text">
              <span class="short">{name}</span>
              {#if properties.narrow}
                <span class="under">{@render lastUsed(folder)}</span>
              {/if}
            </span>
            <MenuButton
              text={{ key: "admin.people.menu", arguments: { name } }}
              icon="ellipsis"
              acts={[{ value: "reassign", text: "admin.people.reassign" }]}
              onAct={() => properties.onReassign(folder)}
            />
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

<style>
  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    min-inline-size: 0;
  }

  .heading {
    margin: 0;
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-text-line-height);
  }

  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
  }

  .short {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .used {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
  }

  .unused {
    padding-inline: var(--space-8);
    border-radius: var(--radius-full);
    background-color: var(--color-warning-surface);
    color: var(--color-warning);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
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
