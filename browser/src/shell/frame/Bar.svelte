<!--
  The bar of the frame (NAV-16.2, NAV-16.4, NAV-2.7, NAV-21.1, NAV-21.2): a `navigation` landmark.
  On the left, from 640 px, what stands for the company, the screens the person may open, the pinned
  items and, at its end, the control of its width; contracted, an item is its icon, its text its
  tooltip and its name (DSG-8.2). At the bottom, under 640 px, Home, `screen.folders`, Search and
  More in columns of equal width; More holds the other screens and the pinned items.
-->
<script lang="ts">
  import {
    COVERS_ATTRIBUTE,
    IconButton,
    Link,
    MenuButton,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import BarLink from "./BarLink.svelte";
  import { otherBarWidth, type BarContents, type BarPlace, type BarWidth } from "./bars";
  import type { BarBrand } from "./brand";
  import Logo from "./Logo.svelte";
  import PinnedList from "./PinnedList.svelte";

  /** The properties of the bar. */
  interface Properties {
    /** Where the bar is. */
    place: BarPlace;
    /** The width of the left bar. */
    width: BarWidth;
    /** What it leads to. */
    contents: BarContents;
    /** What stands for the company on it. */
    brand: BarBrand;
    /** What is done when the person asks for the other width. */
    onWidth: (width: BarWidth) => void;
  }

  const { place, width, contents, brand, onWidth }: Properties = $props();

  const catalog = catalogInUse();
  const isCollapsed = $derived(width === "collapsed");
  const covers = $derived(place === "bottom" ? { [COVERS_ATTRIBUTE]: "bottom" } : {});
  const more = $derived([
    ...contents.more.map(({ href, text, icon }) => ({ href, text, icon })),
    ...(contents.pinned?.kind === "read"
      ? contents.pinned.links.map(({ href, name, icon }) => ({
          href,
          text: { content: name },
          icon,
        }))
      : []),
  ]);
  const isInMore = $derived(contents.more.some((item) => item.screen === contents.current));
</script>

<nav
  class={place === "left" ? "bar ceyx-bar" : "bar ceyx-layer"}
  aria-label={textIn(catalog, "frame.bar.label")}
  data-place={place}
  data-width={place === "left" ? width : undefined}
  {...covers}
>
  {#if place === "left"}
    <div class="brand"><Logo {...brand} {isCollapsed} /></div>
    <div class="middle">
      <ul class="items">
        {#each contents.left as item (item.screen)}
          <li>
            <BarLink
              text={item.text}
              href={item.href}
              icon={item.icon}
              current={item.screen === contents.current}
              {isCollapsed}
            />
          </li>
        {/each}
      </ul>
      {#if contents.pinned !== undefined}
        <PinnedList
          state={contents.pinned}
          {width}
          current={contents.address}
          onRetry={contents.onRetryPinned}
        />
      {/if}
    </div>
    <div class="fold">
      <IconButton
        text={isCollapsed ? "frame.bar.expand" : "frame.bar.collapse"}
        icon={isCollapsed ? "panel-left-open" : "panel-left-close"}
        emphasis="quiet"
        tooltip="beside"
        onActivate={() => onWidth(otherBarWidth(width))}
      />
    </div>
  {:else}
    <ul class="items">
      {#each contents.bottom as item (item.screen)}
        <li>
          <Link
            text={item.text}
            href={item.href}
            icon={item.icon}
            current={item.screen === contents.current}
            place="bottom"
          />
        </li>
      {/each}
      {#if more.length > 0}
        <li>
          <MenuButton
            text="frame.more"
            icon="ellipsis"
            look="bottom"
            acts={more}
            current={isInMore}
          />
        </li>
      {/if}
    </ul>
  {/if}
</nav>

<style>
  .bar {
    box-sizing: border-box;
    display: flex;
  }

  .bar[data-place="left"] {
    position: sticky;
    inset-block-start: 0;
    flex-direction: column;
    block-size: 100dvh;
    padding: var(--space-12) var(--space-8);
  }

  .bar[data-width="collapsed"] {
    inline-size: var(--frame-bar-collapsed);
  }

  .bar[data-width="expanded"] {
    inline-size: var(--frame-bar-expanded);
  }

  .brand {
    display: flex;
    flex: none;
    align-items: center;
    padding-inline: var(--space-2);
  }

  .bar[data-width="expanded"] .brand {
    padding-inline: var(--space-8);
  }

  .middle {
    flex: 1;
    min-block-size: 0;
    margin-inline: calc(var(--space-4) * -1);
    padding-block: var(--space-16) var(--space-8);
    padding-inline: var(--space-4);
    overflow: hidden auto;
    overscroll-behavior: contain;
    scrollbar-width: none;
  }

  /* Its icon stands on the center line of the icons over it. */
  .fold {
    flex: none;
    margin-inline-start: calc(var(--space-2) * -1);
  }

  .items {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .items > :global(li),
  .middle :global(.tooltip-holder) {
    display: grid;
    min-inline-size: 0;
  }

  /* On a phone the bar floats over the lower edge of the page, over what moves under it. */
  .bar[data-place="bottom"] {
    inline-size: 100%;
    block-size: calc(var(--space-48) + var(--space-16));
    padding: var(--space-4);
  }

  .bar[data-place="bottom"] .items {
    display: grid;
    flex: 1;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    gap: var(--space-4);
  }
</style>
