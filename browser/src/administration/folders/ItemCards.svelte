<!--
  The items of a folder as Cards in a grid (NAV-18.3, NAV-17.2): in each, its cover, its
  name as the heading and a Link to its address (NAV-16.3), its place under it, its star (NAV-21.5)
  and the menu of its item (NAV-18.4). Under 640 px the cards are one column (NAV-18.6).
-->
<script lang="ts">
  import { Card, CardGrid, catalogInUse, textIn } from "../../base_components";
  import ChangeChip from "./ChangeChip.svelte";
  import type { ItemNews } from "./changes";
  import ItemMenu from "./ItemMenu.svelte";
  import { iconOf, idOf, itemMay, keyOf, nameOf, placeOf, type LibraryItem } from "./items";
  import { holds, type ItemAct } from "./menu";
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
    /** What another person changed among them, once shown (NAV-21.17). */
    news?: ItemNews | undefined;
    /** Whether the items are being read. */
    loading: boolean;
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

<CardGrid
  loading={properties.loading}
  items={properties.items}
  narrow={properties.narrow}
  standingOut={properties.news}
  {keyOf}
>
  {#snippet card(item: LibraryItem)}
    {@const isFavorite = holds(properties.lists.favorites, idOf(item))}
    {#snippet menu()}
      <ItemMenu
        {item}
        parentMay={properties.parentMay}
        lists={properties.lists}
        onAct={properties.onAct}
      />
    {/snippet}
    {#snippet state()}
      <ChangeChip change={properties.news?.changeOf(keyOf(item))} />
    {/snippet}
    <Card
      {state}
      title={{ content: nameOf(item) }}
      level={2}
      item={{
        href: hrefOf(item),
        cover:
          item.kind === "folder" ? { kind: "folder", icon: iconOf(item) } : { kind: "drawing" },
        star: itemMay(item, "favorites")
          ? {
              text: isFavorite ? "item.favorite.remove" : "item.favorite.add",
              full: isFavorite,
              onPress: () => properties.onAct(item, isFavorite ? "unfavorite" : "favorite"),
            }
          : undefined,
        menu,
      }}
    >
      <p class="ceyx-second">
        {properties.names.nameOrTop(placeOf(item), textIn(catalog, "folders.top"))}
      </p>
    </Card>
  {/snippet}
</CardGrid>
