<!--
  The menu of an item (NAV-18.4): a Menu button, its icon `ellipsis` alone, named `item.menu` with
  the name of the item, holding the items its `may` allows, in their order, with a separator
  before `item.rename` and before `item.delete`.
-->
<script lang="ts">
  import { MenuButton } from "../../base_components";
  import { nameOf, type LibraryItem } from "./items";
  import { itemMenuOf, whenAct, type ItemAct } from "./menu";
  import type { PersonLists } from "./ports";

  /** The properties of the menu of an item. */
  interface Properties {
    /** The item. */
    item: LibraryItem;
    /** The actions of its parent, or, at the top, of the person's capabilities. */
    parentMay: readonly string[];
    /** The person's favorites and pinned items. */
    lists: PersonLists;
    /** What is done when an act is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
  }

  const { item, parentMay, lists, onAct }: Properties = $props();

  const entries = $derived(itemMenuOf({ item, parentMay, lists }));
</script>

{#if entries.length > 0}
  <MenuButton
    text={{ key: "item.menu", arguments: { name: nameOf(item) } }}
    icon="ellipsis"
    look="quiet"
    acts={entries}
    onAct={(value) => whenAct(entries, value, (act) => onAct(item, act))}
  />
{/if}
