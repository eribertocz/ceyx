<!--
  The screen Home (NAV-1.1, NAV-17, NAV-21.3): the hero, with the `h1` `home.question`, under it
  `home.question.what` with the name of the installation, absent without one, and the Search field,
  which opens Search on Enter; then Favorites. "Recent", "Shared with me" and "To repair" are absent
  until their rules enter.
-->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";

  import { SearchField, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import { searchHref } from "../search/text";
  import FavoritesSection from "./FavoritesSection.svelte";
  import type { HomeItem } from "./items";
  import type { HomeSource } from "./source";

  /** The properties of Home. */
  interface Properties {
    /** What Home is drawn from. */
    source: HomeSource;
    /** Counts the acts that changed an item of Home, each of which reads them again. */
    round: number;
    /** The menu of an item of Favorites (NAV-18.4), from the view of folders. */
    menu: Snippet<[HomeItem]>;
    /** Takes an item out of the favorites, or puts it back (NAV-21.5). */
    onStar: (item: HomeItem) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="home">
  <div class="hero ceyx-hero" data-shape="panel" data-narrow={narrow ? "" : undefined}>
    <h1 class="ceyx-hero-title" data-narrow={narrow ? "" : undefined} tabindex="-1">
      {textIn(catalog, "home.question")}
    </h1>
    {#if source.installation !== undefined}
      <p class="ceyx-text">
        {textIn(catalog, { key: "home.question.what", arguments: { name: source.installation } })}
      </p>
    {/if}
    <div class="search">
      <SearchField
        label="search.label"
        look="hero"
        onSearch={(typed) => {
          const href = searchHref(typed);
          if (href !== undefined) {
            source.open(href);
          }
        }}
      />
    </div>
  </div>
  <FavoritesSection
    {source}
    round={properties.round}
    menu={properties.menu}
    onStar={properties.onStar}
    {narrow}
  />
</div>

<style>
  .home {
    display: flex;
    flex-direction: column;
    gap: var(--space-32);
    min-inline-size: 0;
  }

  .hero {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding: var(--space-48);
  }

  .hero[data-narrow] {
    padding: var(--space-24) var(--space-16);
  }

  .search {
    inline-size: 100%;
    max-inline-size: calc(var(--breakpoint-medium) - var(--space-32));
    margin-block-start: var(--space-16);
  }
</style>
