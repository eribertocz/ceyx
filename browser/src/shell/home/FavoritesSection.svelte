<!--
  Favorites on Home (NAV-17.2, NAV-17.4): the `h2` `home.favorites`, with the `id` `favorites`,
  then the items of `favorites` in the person's order, as Cards in a grid: in each, the icon of its
  kind, its name as the heading and a Link to its address (NAV-16.3), its place under it, and its
  menu button (NAV-18.4). The first 20, and "Load more" for the next 20. With none, the line
  `home.favorites.empty` in `text-muted`; while read, four skeleton cards; on a failure, the Error
  state with `common.retry`. Under 640 px the cards are one column.
-->
<script lang="ts">
  import { onMount, untrack, type Snippet } from "svelte";

  import { Card, ErrorState, Link, LoadMore, catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import { Favorites } from "./favorites.svelte";
  import { homeHref, homeIcon, homeKey, homeName, type HomeItem } from "./items";
  import { HomeFolderNames, placeText } from "./names.svelte";
  import type { HomeSource } from "./source";

  /** The skeleton cards while Favorites are read. */
  const SKELETONS = [0, 1, 2, 3];

  /** The properties of Favorites. */
  interface Properties {
    /** What Home is drawn from. */
    source: HomeSource;
    /** Whether the cards are one column (under 640 px). */
    narrow: boolean;
    /** The menu of an item (NAV-18.4), from the view of folders. */
    menu: Snippet<[HomeItem]> | undefined;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  const favorites = new Favorites(source.calls, source.favorites);
  const names = new HomeFolderNames(source.calls);

  onMount(() => {
    void favorites.load();
  });

  /** `count` as a count of a message, in the person's formats. */
  function countOf(count: number) {
    return { count, shown: new Intl.NumberFormat(source.formats).format(count) };
  }
</script>

<section class="favorites" aria-labelledby="favorites">
  <h2 class="heading" id="favorites" tabindex="-1">{textIn(catalog, "home.favorites")}</h2>
  {#if favorites.state === "loading"}
    <ul class="cards" data-narrow={properties.narrow ? "" : undefined} aria-busy="true">
      {#each SKELETONS as index (index)}
        <li class="skeleton"></li>
      {/each}
    </ul>
  {:else if favorites.state === "failed" && favorites.failure !== undefined}
    <ErrorState
      cause={favorites.failure.cause}
      requestId={favorites.failure.requestId}
      onRetry={() => void favorites.load()}
    />
  {:else if favorites.items.length === 0 && favorites.next === 0}
    <p class="empty">{textIn(catalog, "home.favorites.empty")}</p>
  {:else}
    <ul class="cards" data-narrow={properties.narrow ? "" : undefined}>
      {#each favorites.items as item (homeKey(item))}
        <li>
          <Card title={{ content: homeName(item) }} level={3}>
            <span class="kind"><Icon name={homeIcon(item)} /></span>
            <Link text={{ content: homeName(item) }} href={homeHref(item)} />
            <p class="place">{placeText(item, names, textIn(catalog, "folders.top"))}</p>
            {#if properties.menu !== undefined}
              <span class="menu">{@render properties.menu(item)}</span>
            {/if}
          </Card>
        </li>
      {/each}
    </ul>
    {#if favorites.next > 0}
      <LoadMore
        count={countOf(favorites.next)}
        onLoad={async () => countOf(await favorites.more())}
        announce={(words) => source.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</section>

<style>
  .favorites {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .heading {
    margin: 0;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }

  .heading:focus {
    outline: none;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--frame-bar-expanded), 1fr));
    gap: var(--space-16);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .cards[data-narrow] {
    grid-template-columns: 1fr;
  }

  .skeleton {
    block-size: calc(var(--space-48) * 2);
    border-radius: var(--radius-panel);
    background-color: var(--color-skeleton);
  }

  .kind {
    display: inline-flex;
  }

  .place,
  .empty {
    margin: 0;
    color: var(--color-text-muted);
  }

  .menu {
    align-self: flex-end;
  }

  @media (forced-colors: active) {
    .skeleton {
      background-color: GrayText;
    }
  }
</style>
