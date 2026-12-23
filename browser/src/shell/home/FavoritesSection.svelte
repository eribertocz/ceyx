<!--
  Favorites on Home (NAV-17.2, NAV-17.4, NAV-21.3): the `h2` `home.favorites`, with the `id`
  `favorites`, and beside it their count once every one was read; then the items of `favorites` in
  the person's order, as Cards in a grid: in each, its cover, its name as the heading and a Link to
  its address (NAV-16.3), its place under it, its star (NAV-21.5) and its menu button (NAV-18.4).
  The first 20, and "Load more" for the next 20. With none, `home.favorites.empty`; while read, four
  skeleton cards; on a failure, the Error state with `common.retry`. Under 640 px the cards are one
  column.
-->
<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from "svelte";

  import {
    Card,
    CardGrid,
    EmptyState,
    ErrorState,
    LoadMore,
    catalogInUse,
    afterPaint,
    textIn,
  } from "../../base_components";
  import { Favorites } from "./favorites.svelte";
  import { homeHref, homeIcon, homeKey, homeName, type HomeItem } from "./items";
  import { HomeFolderNames, placeText } from "./names.svelte";
  import type { HomeSource } from "./source";

  /** The properties of Favorites. */
  interface Properties {
    /** What Home is drawn from. */
    source: HomeSource;
    /** Counts the acts that changed an item, each of which reads them again. */
    round: number;
    /** Whether the cards are one column (under 640 px). */
    narrow: boolean;
    /** The menu of an item (NAV-18.4), from the view of folders. */
    menu: Snippet<[HomeItem]>;
    /** What the star of an item does. */
    onStar: (item: HomeItem) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  const favorites = new Favorites(source.calls, source.favorites);
  const names = new HomeFolderNames(source.calls);
  let section: HTMLElement | undefined = $state();

  onMount(() => {
    void favorites.load();
  });

  let seen = untrack(() => properties.round);
  $effect(() => {
    const { round } = properties;
    if (round !== seen) {
      seen = round;
      untrack(() => void favorites.refresh());
    }
  });

  $effect(() => {
    void source.favorites();
    untrack(() => void favorites.follow());
  });

  /**
   * Takes `item` out of the favorites: its card leaves, and the focus goes to the star that takes
   * its place, else to the heading (DSG-5.8). The star shows first that it was pressed (UXQ-1.3).
   */
  async function takeOut(item: HomeItem): Promise<void> {
    await new Promise<void>(afterPaint);
    const index = favorites.items.indexOf(item);
    properties.onStar(item);
    await tick();
    const stars = section?.querySelectorAll<HTMLElement>(
      '[data-key] [data-component="icon-button"]',
    );
    const next = stars?.[Math.min(index, stars.length - 1)];
    (next ?? section?.querySelector<HTMLElement>("#favorites"))?.focus();
  }

  /** `count` as a count of a message, in the person's formats. */
  function countOf(count: number) {
    return { count, shown: new Intl.NumberFormat(source.formats).format(count) };
  }
</script>

<section class="favorites" aria-labelledby="favorites" bind:this={section}>
  <div class="head">
    <h2 class="ceyx-heading" id="favorites" tabindex="-1">{textIn(catalog, "home.favorites")}</h2>
    {#if favorites.state === "ready" && favorites.next === 0 && favorites.items.length > 0}
      <span class="ceyx-second ceyx-changing">{countOf(favorites.items.length).shown}</span>
    {/if}
  </div>
  {#if favorites.state === "loading"}
    <CardGrid items={[]} loading={true} narrow={properties.narrow} keyOf={homeKey} />
  {:else if favorites.state === "failed" && favorites.failure !== undefined}
    <ErrorState
      cause={favorites.failure.cause}
      requestId={favorites.failure.requestId}
      onRetry={() => void favorites.load()}
    />
  {:else if favorites.items.length === 0 && favorites.next === 0}
    <EmptyState place="list" icon="star" cause="home.favorites.empty" />
  {:else}
    <CardGrid items={favorites.items} narrow={properties.narrow} keyOf={homeKey}>
      {#snippet card(item: HomeItem)}
        {#snippet menu()}{@render properties.menu(item)}{/snippet}
        <Card
          title={{ content: homeName(item) }}
          level={3}
          item={{
            href: homeHref(item),
            cover:
              item.kind === "folder"
                ? { kind: "folder", icon: homeIcon(item) }
                : { kind: "drawing" },
            star: {
              text: "item.favorite.remove",
              full: true,
              onPress: () => void takeOut(item),
            },
            menu,
          }}
        >
          <p class="ceyx-second">{placeText(item, names, textIn(catalog, "folders.top"))}</p>
        </Card>
      {/snippet}
    </CardGrid>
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
    /* Under the top bar, whose height is the scroll padding of the window (DSG-5.7). */
    scroll-margin-block-start: calc(var(--space-24) + var(--space-4));
  }

  .head {
    display: flex;
    align-items: baseline;
    gap: var(--space-12);
  }
</style>
