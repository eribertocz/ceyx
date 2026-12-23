<!--
  A section of the Trash bin (NAV-20.1, NAV-20.2, NAV-20.4): its `h2` and a List with columns in
  pages with "Load more". A row is its name with the icon of its kind; where it was; deleted; and
  removed for good, each a date in the person's formats. It ends with the Button
  `item.recover`, when its `may` holds `delete`. Under 640 px a row is its name with the date it is
  removed under it, and the Button is an Icon button with that name (NAV-21.8).
-->
<script lang="ts" generics="T">
  import {
    Button,
    ErrorState,
    IconButton,
    ListWithColumns,
    LoadMore,
    Tile,
    catalogInUse,
    textIn,
    type Text,
  } from "../../base_components";
  import { countOf } from "./dates";
  import { iconOf, itemMay, keyOf, nameOf, type LibraryItem } from "./items";
  import type { FolderNames } from "./names.svelte";
  import type { PagedList } from "./paged.svelte";
  import { PAGE_SIZE } from "./paged.svelte";
  import type { FolderPorts } from "./ports";
  import { trashDate, whereItWas } from "./trash.svelte";

  /** A column of a section. */
  type Column = "name" | "where" | "since" | "until";

  /** The properties of a section. */
  interface Properties<T> {
    /** Its heading. */
    heading: Text;
    /** Its list, read in pages. */
    list: PagedList<T>;
    /** Each item of the list as an item of the library. */
    itemOf: (value: T) => LibraryItem;
    /** Whether a row is its name with the date under it (under 640 px). */
    narrow: boolean;
    /** The names of the folders where items were. */
    names: FolderNames;
    /** What the screen is drawn with. */
    ports: FolderPorts;
    /** What `item.recover` does. */
    onRecover: (item: LibraryItem) => void;
  }

  const properties: Properties<T> = $props();

  const catalog = catalogInUse();
  const items = $derived(properties.list.items.map(properties.itemOf));
  const columns = $derived(
    properties.narrow
      ? [{ key: "name" as const, header: "folders.name" as const }]
      : [
          { key: "name" as const, header: "folders.name" as const, width: "wide" as const },
          { key: "where" as const, header: "trash.where" as const },
          { key: "since" as const, header: "trash.since" as const, width: "narrow" as const },
          { key: "until" as const, header: "trash.until" as const, width: "narrow" as const },
        ],
  );

  /** Where `item` was, as text. */
  function whereText(item: LibraryItem): string {
    const where = whereItWas(item);
    if (where.kind === "top") {
      return textIn(catalog, "folders.top");
    }
    const naming = properties.names.of(where.folder);
    if (naming.kind === "gone") {
      return textIn(catalog, "trash.from_gone");
    }
    const name = naming.kind === "named" ? naming.name : "";
    return where.kind === "with"
      ? textIn(catalog, { key: "trash.with", arguments: { name } })
      : name;
  }
</script>

{#if properties.list.state === "failed" && properties.list.failure !== undefined}
  <section class="ceyx-part">
    <h2 class="ceyx-heading">{textIn(catalog, properties.heading)}</h2>
    <ErrorState
      cause={properties.list.failure.cause}
      requestId={properties.list.failure.requestId}
      onRetry={() => void properties.list.load()}
    />
  </section>
{:else if properties.list.state === "loading" || items.length > 0}
  <section class="ceyx-part">
    <h2 class="ceyx-heading">{textIn(catalog, properties.heading)}</h2>
    <ListWithColumns
      label={properties.heading}
      {columns}
      {items}
      {keyOf}
      loading={properties.list.state === "loading"}
      actsRoom={properties.narrow ? "icon" : "button"}
    >
      {#snippet lead(item: LibraryItem)}
        <Tile icon={iconOf(item)} tone={item.kind === "folder" ? "folder" : "item"} />
      {/snippet}
      {#snippet acts(item: LibraryItem)}
        {#if itemMay(item, "delete")}
          {@const recover = () => properties.onRecover(item)}
          {#if properties.narrow}
            <IconButton
              text="item.recover"
              icon="undo-2"
              emphasis="quiet"
              tooltip="end"
              onActivate={recover}
            />
          {:else}
            <Button text="item.recover" icon="undo-2" onActivate={recover} />
          {/if}
        {/if}
      {/snippet}
      {#snippet cell(item: LibraryItem, column: Column)}
        {#if column === "name"}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{nameOf(item)}</span>
            {#if properties.narrow}
              <span class="ceyx-second">{trashDate(item, "until", properties.ports.formats)}</span>
            {/if}
          </span>
        {:else}
          <span class="ceyx-second">
            {column === "where"
              ? whereText(item)
              : trashDate(item, column, properties.ports.formats)}
          </span>
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if properties.list.after !== undefined && properties.list.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, properties.ports.formats)}
        onLoad={async () => countOf(await properties.list.more(), properties.ports.formats)}
        announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  </section>
{/if}
