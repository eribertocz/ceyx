<!--
  The contents of the open folder (NAV-18.3, NAV-18.5): its items as a List with columns or as
  Cards, with "Load more" while entries remain; while the entries are read, the skeleton of the
  list or of the cards; with nothing in it, the card `folders.empty` and, when the folder's `may` holds
  `create`, the Button `folders.import` (NAV-21.16); a failed read shows the Error state with "Retry"
  in its own place.
-->
<script lang="ts">
  import { EmptyState, ErrorState, Following, LoadMore } from "../../base_components";
  import type { ItemNews } from "./changes";
  import { countOf } from "./dates";
  import ItemCards from "./ItemCards.svelte";
  import ItemList from "./ItemList.svelte";
  import { keyOf, type LibraryItem } from "./items";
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
    /** What another person changed among them, once shown (NAV-21.17). */
    news?: ItemNews | undefined;
    /** What the screen is drawn with. */
    ports: FolderPorts;
    /** What is done when an act of a menu is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
    /** What the Button `folders.import` does. */
    onImport: () => void;
  }

  const properties: Properties = $props();

  const listing = $derived(properties.listing);
  /** How the items are drawn, a paint after the choice, which answers first (UXQ-1.3). */
  const view = new Following(() => properties.view);
  const rows = $derived(listing.rows);
  const loading = $derived(listing.isLoading);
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
{:else if rows.length === 0 && !loading}
  <EmptyState
    place="list"
    icon="folder-open"
    cause="folders.empty"
    {...properties.mayCreate ? { action: "folders.import", onAction: properties.onImport } : {}}
  />
{:else if view.current === "list"}
  <ItemList
    folderName={properties.folderName}
    items={rows}
    order={listing.order}
    onOrder={(order: EntryOrder) => void listing.sort(order)}
    {selected}
    news={properties.news}
    narrow={properties.narrow}
    places={properties.ports.places}
    parentMay={properties.parentMay}
    lists={properties.ports.lists()}
    onAct={properties.onAct}
    loading={rows.length === 0}
  />
{:else}
  <ItemCards
    items={rows}
    narrow={properties.narrow}
    places={properties.ports.places}
    names={properties.names}
    news={properties.news}
    parentMay={properties.parentMay}
    lists={properties.ports.lists()}
    onAct={properties.onAct}
    loading={rows.length === 0}
  />
{/if}
{#if listing.entries.after !== undefined && listing.entries.state === "ready"}
  <LoadMore
    count={countOf(PAGE_SIZE, properties.ports.formats)}
    onLoad={async () => countOf(await listing.entries.more(), properties.ports.formats)}
    announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
  />
{/if}
