<!--
  Home for its tests: drawn from the invented library, with a menu button per item that names it,
  as the composition gives the menu of the view of folders, and a star that takes an item out of the
  favorites, as the acts of the person do.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import type { Identifier } from "../../../src/contracts";
  import type { HomeItem, HomeSource } from "../../../src/shell/home";
  import Home from "../../../src/shell/home/Home.svelte";

  /** The properties of the harness. */
  interface Properties {
    /** What Home is drawn from, without its favorites. */
    source: Omit<HomeSource, "favorites">;
    /** The favorites at first. */
    favorites: readonly Identifier[];
    /** Counts the acts that changed an item. */
    round?: number;
    /** Told each item whose star was pressed. */
    onStar?: (item: HomeItem) => void;
  }

  const { source, favorites, round = 0, onStar }: Properties = $props();

  let now = $state.raw(untrack(() => favorites));

  /** The identifier of `item`. */
  function idOf(item: HomeItem): string {
    return item.kind === "folder" ? item.folder.id.text : item.entry.id.text;
  }

  /** The star of `item`, pressed. */
  function starred(item: HomeItem): void {
    now = now.filter((each) => each.text !== idOf(item));
    onStar?.(item);
  }
</script>

{#snippet menu(item: HomeItem)}
  <button type="button" data-menu={idOf(item)}>Menu</button>
{/snippet}

<Home source={{ ...untrack(() => source), favorites: () => now }} {round} {menu} onStar={starred} />
