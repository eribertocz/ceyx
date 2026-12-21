<!--
  The items of a folder as a List with columns (NAV-18.3, NAV-18.6): name with the icon of its
  kind, kind, last published and the mark `folders.reviewed`; the headers name and last published
  sort. The name of a folder is a Link to its address; the name of an entry is text. Each row ends
  with the menu of its item (NAV-18.4), which Shift+F10 or the Menu key on the row opens too.
  Under 640 px the row is the name with the kind under it.
-->
<script lang="ts">
  import { ListWithColumns, Link, catalogInUse, textIn, type Sort } from "../../base_components";
  import { Icon } from "../../icons";
  import ItemMenu from "./ItemMenu.svelte";
  import { iconOf, keyOf, kindTextOf, nameOf, nothingToDo, type LibraryItem } from "./items";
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
    /** Whether the entries are being read, so that the list shows its skeleton. */
    loading?: boolean;
  }

  const properties: Properties = $props();

  /** The Empty state of the list, never drawn: the folder's line takes the place of the list. */
  const EMPTY_STATE = {
    empty: { cause: "folders.empty", action: "folders.import", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  const columns = $derived(
    properties.narrow
      ? [{ key: "name" as const, header: "folders.name" as const, sortable: true }]
      : [
          { key: "name" as const, header: "folders.name" as const, sortable: true },
          { key: "kind" as const, header: "folders.kind" as const },
          { key: "published" as const, header: "folders.last_published" as const, sortable: true },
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
<div class="items" onkeydown={onKeyDown}>
  <ListWithColumns
    label={{ key: "folders.list", arguments: { name: properties.folderName } }}
    {columns}
    items={properties.items}
    {keyOf}
    {sort}
    onSort={(next) => properties.onOrder(next.column === "published" ? "changed" : "name")}
    selected={properties.selected}
    loading={properties.loading ?? false}
    {...EMPTY_STATE}
  >
    {#snippet cell(item, column)}
      {#if column === "name"}
        <span class="name">
          <Icon name={iconOf(item)} />
          <span class="text">
            {#if item.kind === "folder" && properties.places !== undefined}
              <Link
                text={{ content: nameOf(item) }}
                href={properties.places.folder(item.folder.id)}
              />
            {:else}
              <span data-item={keyOf(item)} tabindex="-1">{nameOf(item)}</span>
            {/if}
            {#if properties.narrow}
              <span class="under">{textIn(catalog, kindTextOf(item))}</span>
            {/if}
          </span>
        </span>
        <ItemMenu
          {item}
          parentMay={properties.parentMay}
          lists={properties.lists}
          onAct={properties.onAct}
        />
      {:else if column === "kind"}
        {textIn(catalog, kindTextOf(item))}
      {:else if column === "published"}
        {@const published = publishedText(item)}
        {#if published !== undefined}{textIn(catalog, published)}{/if}
      {:else if item.kind === "entry" && item.entry.endorsed !== undefined}
        <span class="reviewed">
          <Icon name="badge-check" />{textIn(catalog, "folders.reviewed")}
        </span>
      {/if}
    {/snippet}
  </ListWithColumns>
</div>

<style>
  .items {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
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
    flex-direction: column;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .text > :global(.ceyx-link) {
    block-size: var(--space-24);
  }

  .under {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .reviewed {
    display: inline-flex;
    align-items: center;
    gap: var(--space-4);
  }
</style>
