<!--
  The screen Home (NAV-1.1, NAV-17, NAV-12). Of 0.2.0, without a source: its title, the `h1` of
  the screen (NAV-6.6). Of 0.3.0, with its source: the `h1` `screen.home`, visually hidden; the
  Search field `search.label` across the content; and the section Favorites, or, on
  `/?search=<text>`, the results of the search in its place (NAV-17.1, NAV-17.3). "Recent",
  "Shared with me" and "To repair" are absent until their rules enter, and `home.empty` is not
  shown. Escape in the field clears it and, on the results, opens `/`.
-->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  import { SearchField, catalogInUse, textIn } from "../base_components";
  import { widthOf } from "../design_layer";
  import FavoritesSection from "./home/FavoritesSection.svelte";
  import { searchHref } from "./home/search.svelte";
  import SearchResultsList from "./home/SearchResultsList.svelte";
  import type { HomeItem } from "./home/items";
  import type { HomeSource } from "./home/source";

  /** The properties of Home. */
  interface Properties {
    /** What Home of 0.3.0 is drawn from; Home of 0.2.0 without it. */
    source?: HomeSource | undefined;
    /** The menu of an item of Favorites (NAV-18.4), from the view of folders. */
    menu?: Snippet<[HomeItem]> | undefined;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
</script>

<svelte:window bind:innerWidth={viewportWidth} />

{#if source === undefined}
  <h1 class="title">{textIn(catalog, "screen.home")}</h1>
{:else}
  <div class="home">
    <h1 class="hidden" tabindex="-1">{textIn(catalog, "screen.home")}</h1>
    <div class="search">
      <SearchField
        label="search.label"
        value={source.search ?? ""}
        onSearch={(typed) => {
          const href = searchHref(typed);
          if (href !== undefined) {
            source.open(href);
          }
        }}
        onClear={() => {
          if (source.search !== undefined) {
            source.open("/");
          }
        }}
      />
    </div>
    {#if source.search === undefined}
      <FavoritesSection {source} menu={properties.menu} {narrow} />
    {:else}
      {#key source.search}
        <SearchResultsList {source} text={source.search} {narrow} />
      {/key}
    {/if}
  </div>
{/if}

<style>
  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .home {
    display: flex;
    flex-direction: column;
    gap: var(--space-24);
    min-inline-size: 0;
  }

  .search {
    display: flex;
    flex-direction: column;
  }

  .search > :global(.ceyx-search) {
    display: flex;
  }

  .hidden {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
