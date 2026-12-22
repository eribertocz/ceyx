<!--
  The items of a folder as Cards in a grid (NAV-18.3, NAV-17.2): in each, the icon of its kind,
  its name as the heading and a Link to its address (NAV-16.3), its place under it, and the menu
  of its item (NAV-18.4). Under 640 px the cards are one column (NAV-18.6).
-->
<script lang="ts">
  import { Card, Link, catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import ItemMenu from "./ItemMenu.svelte";
  import { iconOf, keyOf, nameOf, placeOf, type LibraryItem } from "./items";
  import type { ItemAct } from "./menu";
  import type { FolderNames } from "./names.svelte";
  import type { PersonLists, Places } from "./ports";

  /** The properties of the cards of items. */
  interface Properties {
    /** The items, in their order. */
    items: readonly LibraryItem[];
    /** Whether the cards are one column (under 640 px). */
    narrow: boolean;
    /** The addresses of the places. */
    places: Places;
    /** The names of the folders, for the place of each item. */
    names: FolderNames;
    /** The actions of the parent of each item. */
    parentMay: readonly string[];
    /** The person's favorites and pinned items. */
    lists: PersonLists;
    /** What is done when an act of a menu is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();

  /** The address of `item`. */
  function hrefOf(item: LibraryItem): string {
    return item.kind === "folder"
      ? properties.places.folder(item.folder.id)
      : properties.places.entry(item.entry);
  }
</script>

<ul class="cards" data-narrow={properties.narrow ? "" : undefined}>
  {#each properties.items as item (keyOf(item))}
    <li>
      <Card title={{ content: nameOf(item) }} level={2}>
        <span class="kind"><Icon name={iconOf(item)} /></span>
        <Link text={{ content: nameOf(item) }} href={hrefOf(item)} />
        <p class="place">
          {properties.names.nameOrTop(placeOf(item), textIn(catalog, "folders.top"))}
        </p>
        <span class="menu">
          <ItemMenu
            {item}
            parentMay={properties.parentMay}
            lists={properties.lists}
            onAct={properties.onAct}
          />
        </span>
      </Card>
    </li>
  {/each}
</ul>

<style>
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--frame-bar-expanded)), 1fr));
    gap: var(--space-16);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .cards[data-narrow] {
    grid-template-columns: 1fr;
  }

  .kind {
    display: inline-flex;
  }

  .place {
    margin: 0;
    color: var(--color-text-muted);
  }

  .menu {
    align-self: flex-end;
  }
</style>
