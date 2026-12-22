<!--
  The contents of the open folder (NAV-18.3, NAV-18.5): its items as a List with columns or as
  Cards, with "Load more" while entries remain; while the entries are read, the skeleton of the
  list; with nothing in it, the line `folders.empty` in `text-muted` and, when the folder's `may`
  holds `create`, the Button `folders.import`; a failed read shows the Error state with "Retry"
  in its own place.
-->
<script lang="ts">
  import {
    Button,
    ErrorState,
    ListWithColumns,
    LoadMore,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { countOf } from "./dates";
  import ItemCards from "./ItemCards.svelte";
  import ItemList from "./ItemList.svelte";
  import { keyOf, nothingToDo, type LibraryItem } from "./items";
  import type { EntryOrder, FolderListing } from "./listing.svelte";
  import type { ItemAct } from "./menu";
  import type { FolderNames } from "./names.svelte";
  import { PAGE_SIZE } from "./paged.svelte";
  import type { FolderPorts } from "./ports";

  /** The properties of the contents. */
  interface Properties {
    /** The open folder. */
    listing: FolderListing;
    /** Its name, for the label of the list. */
    folderName: string;
    /** How the items are drawn. */
    view: "list" | "cards";
    /** Whether the screen is under 640 px. */
    narrow: boolean;
    /** Whether the folder's `may` holds `create`. */
    mayCreate: boolean;
    /** The actions of the parent of the items. */
    parentMay: readonly string[];
    /** The names of the folders. */
    names: FolderNames;
    /** What the screen is drawn with. */
    ports: FolderPorts;
    /** What is done when an act of a menu is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
    /** What the Button `folders.import` does. */
    onImport: () => void;
  }

  const properties: Properties = $props();

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: {
      cause: "folders.empty",
      action: "folders.import",
      onAction: nothingToDo,
    },
  } as const;

  /** The items of the skeleton of the list while its first page is read. */
  /** What tells an item of the skeleton from the others. */
  const SKELETON_KEYS = { keyOf } as const;
  const NO_ITEMS: readonly LibraryItem[] = [];

  const catalog = catalogInUse();
  const listing = $derived(properties.listing);
  const rows = $derived(listing.rows);
  const loading = $derived(listing.entries.state === "loading" && listing.folder !== undefined);
  const selected = $derived(
    listing.placed === undefined ? [] : [keyOf({ kind: "entry", entry: listing.placed })],
  );
</script>

{#if listing.entries.state === "failed" && listing.entries.failure !== undefined}
  <ErrorState
    cause={listing.entries.failure.cause}
    requestId={listing.entries.failure.requestId}
    onRetry={() => void listing.entries.load()}
  />
{:else if loading && rows.length === 0}
  <ListWithColumns
    label={{ key: "folders.list", arguments: { name: properties.folderName } }}
    columns={[{ key: "name", header: "folders.name" }]}
    items={NO_ITEMS}
    {...SKELETON_KEYS}
    loading={true}
    {...EMPTY_STATE}
  >
    {#snippet cell()}{/snippet}
  </ListWithColumns>
{:else if rows.length === 0}
  <div class="empty">
    <p class="line">{textIn(catalog, "folders.empty")}</p>
    {#if properties.mayCreate}
      <Button text="folders.import" icon="file-up" onActivate={properties.onImport} />
    {/if}
  </div>
{:else if properties.view === "list"}
  <ItemList
    folderName={properties.folderName}
    items={rows}
    order={listing.order}
    onOrder={(order: EntryOrder) => void listing.sort(order)}
    {selected}
    narrow={properties.narrow}
    places={properties.ports.places}
    parentMay={properties.parentMay}
    lists={properties.ports.lists()}
    onAct={properties.onAct}
  />
{:else}
  <ItemCards
    items={rows}
    narrow={properties.narrow}
    places={properties.ports.places}
    names={properties.names}
    parentMay={properties.parentMay}
    lists={properties.ports.lists()}
    onAct={properties.onAct}
  />
{/if}
{#if listing.entries.after !== undefined && listing.entries.state === "ready"}
  <LoadMore
    count={countOf(PAGE_SIZE, properties.ports.formats)}
    onLoad={async () => countOf(await listing.entries.more(), properties.ports.formats)}
    announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
  />
{/if}

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-12);
  }

  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
