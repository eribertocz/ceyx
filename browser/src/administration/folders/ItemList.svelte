<!--
  The items of a folder as a List with columns (NAV-18.3, NAV-18.6): name with the icon of its
  kind, kind, last published and the mark `folders.reviewed`; the headers name and last published
  sort. The name of a folder is a Link to its address; the name of an entry is text. Each row ends
  with the menu of its item (NAV-18.4), which Shift+F10 or the Menu key on the row opens too.
  Under 640 px the row is the name with the kind under it; on a wider screen a list that has less
  room than that, beside the tree, puts the kind under the name too and keeps its other columns.
-->
<script lang="ts">
  import {
    Chip,
    Link,
    ListWithColumns,
    Tile,
    catalogInUse,
    textIn,
    whenResized,
    type Sort,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import ChangeChip from "./ChangeChip.svelte";
  import type { ItemNews } from "./changes";
  import ItemMenu from "./ItemMenu.svelte";
  import { iconOf, keyOf, kindTextOf, nameOf, type LibraryItem } from "./items";
  import { rowMenuButton } from "./keys";
  import type { ItemAct } from "./menu";
  import type { PersonLists, Places } from "./ports";
  import { publishedText } from "./published";

  /** A column of the list. */
  type Column = "name" | "kind" | "published" | "reviewed";

  /** The properties of the list of items. */
  interface Properties {
    /** The name of the open folder, for the label of the list. */
    folderName: string;
    /** The items, in their order. */
    items: readonly LibraryItem[];
    /** The order of the entries. */
    order: "name" | "changed";
    /** What is done when a header sorts. */
    onOrder: (order: "name" | "changed") => void;
    /** The keys of the items selected: the place of an entry. */
    selected: readonly string[];
    /** Whether the row is the name with the kind under it (under 640 px). */
    narrow: boolean;
    /**
     * The addresses of the places, for the Link of each folder; none in the area Folders of
     * Administration (NAV-15.3), whose tree opens a folder, where the list is name, kind and last
     * published, and the name of a folder is text.
     */
    places?: Places | undefined;
    /** The actions of the parent of each item: the open folder, or the capabilities at the top. */
    parentMay: readonly string[];
    /** The person's favorites and pinned items. */
    lists: PersonLists;
    /** What is done when an act of a menu is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
    /** What another person changed among them, once shown (NAV-21.17). */
    news?: ItemNews | undefined;
    /** Whether the entries are being read, so that the list shows its skeleton. */
    loading: boolean;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  /** The width of the list, in CSS px; 0 while the page has not drawn it. */
  let width = $state(0);
  /** Whether the kind stands under the name: on a phone, or beside the tree of a small screen. */
  const isKindUnder = $derived(properties.narrow || (width > 0 && widthOf(width) === "narrow"));
  const columns = $derived(
    properties.narrow
      ? [{ key: "name" as const, header: "folders.name" as const, sortable: true }]
      : [
          {
            key: "name" as const,
            header: "folders.name" as const,
            sortable: true,
            width: "wide" as const,
          },
          ...(isKindUnder
            ? []
            : [
                { key: "kind" as const, header: "folders.kind" as const, width: "narrow" as const },
              ]),
          {
            key: "published" as const,
            header: "folders.last_published" as const,
            sortable: true,
            width: isKindUnder ? ("narrow" as const) : ("normal" as const),
          },
          ...(properties.places === undefined
            ? []
            : [{ key: "reviewed" as const, header: "folders.reviewed" as const }]),
        ],
  );
  const sort: Sort<Column> = $derived(
    properties.order === "name"
      ? { column: "name", direction: "ascending" }
      : { column: "published", direction: "descending" },
  );

  /** Follows the width of the list. */
  function followWidth(element: HTMLElement): { readonly destroy: () => void } {
    const measure = (): void => {
      width = element.clientWidth;
    };
    measure();
    return { destroy: whenResized([element], measure) };
  }

  /** Opens the menu of the row of the event's target, as Shift+F10 and the Menu key ask. */
  function onKeyDown(event: KeyboardEvent): void {
    const button = rowMenuButton(event);
    if (button !== undefined) {
      event.preventDefault();
      button.click();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions: Shift+F10 and the Menu key open the menu of the row, whose button is the control (NAV-18.4) -->
<div class="items" onkeydown={onKeyDown} use:followWidth>
  <ListWithColumns
    label={{ key: "folders.list", arguments: { name: properties.folderName } }}
    {columns}
    items={properties.items}
    {keyOf}
    {sort}
    onSort={(next) => properties.onOrder(next.column === "published" ? "changed" : "name")}
    selected={properties.selected}
    standingOut={properties.news}
    loading={properties.loading}
  >
    {#snippet lead(item)}
      <Tile
        icon={iconOf(item)}
        tone={item.kind === "folder" ? "folder" : "item"}
        news={properties.news?.holds(keyOf(item)) ?? false}
      />
    {/snippet}
    {#snippet acts(item)}
      <ItemMenu
        {item}
        parentMay={properties.parentMay}
        lists={properties.lists}
        onAct={properties.onAct}
      />
    {/snippet}
    {#snippet cell(item, column)}
      {#if column === "name"}
        <span class="ceyx-stack">
          <span class="ceyx-named">
            {#if item.kind === "folder" && properties.places !== undefined}
              <Link
                text={{ content: nameOf(item) }}
                href={properties.places.folder(item.folder.id)}
                names="row"
              />
            {:else}
              <span class="ceyx-strong" data-item={keyOf(item)} tabindex="-1">{nameOf(item)}</span>
            {/if}
            <ChangeChip change={properties.news?.changeOf(keyOf(item))} />
          </span>
          {#if isKindUnder}
            <span class="ceyx-second">{textIn(catalog, kindTextOf(item))}</span>
          {/if}
        </span>
      {:else if column === "kind"}
        <span class="ceyx-second">{textIn(catalog, kindTextOf(item))}</span>
      {:else if column === "published"}
        {@const published = publishedText(item)}
        {#if published !== undefined}
          <span class="ceyx-second">{textIn(catalog, published)}</span>
        {/if}
      {:else if item.kind === "entry" && item.entry.endorsed !== undefined}
        <Chip text="folders.reviewed" icon="badge-check" tone="positive" />
      {/if}
    {/snippet}
  </ListWithColumns>
</div>

<style>
  .items {
    min-inline-size: 0;
  }
</style>
