<!--
  Home of 0.3.0 for its tests: drawn from the invented library, with a menu button per item that
  names it, as the composition gives the menu of the view of folders.
-->
<script lang="ts">
  import type { HomeItem, HomeSource } from "../../../src/shell/home";
  import Home from "../../../src/shell/Home.svelte";

  /** The properties of the harness. */
  interface Properties {
    /** What Home is drawn from, without its menu. */
    source: HomeSource;
  }

  const { source }: Properties = $props();
</script>

{#snippet menu(item: HomeItem)}
  <button
    type="button"
    data-menu={item.kind === "folder" ? item.folder.id.text : item.entry.id.text}
  >
    Menu
  </button>
{/snippet}

<Home {source} {menu} />
