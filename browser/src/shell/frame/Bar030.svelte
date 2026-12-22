<!--
  The bar of the frame of 0.3.0 (NAV-16.2, NAV-16.4, NAV-2.7): a `navigation` landmark. On the
  left, from 640 px, the control of its width, Home, Folders, Favorites and Administration, then
  the pinned items; collapsed, an item is its icon, its text its tooltip and its name (DSG-8.2); at the bottom, under 640 px, Home, Search, which opens Home with the focus in
  its search field, and More, which holds Folders, Favorites, Administration and the pinned items.
-->
<script lang="ts">
  import {
    COVERS_ATTRIBUTE,
    Button,
    IconButton,
    Link,
    MenuButton,
    Tooltip,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { Icon } from "../../icons";
  import { otherBarWidth, type BarPlace, type BarWidth } from "./bars";
  import { leftLinks030, moreAct, moreLinks030, type BarLink030 } from "./items030";
  import type { PinnedState } from "./pinned.svelte";
  import PinnedList from "./PinnedList.svelte";

  /** The properties of the bar. */
  interface Properties {
    /** Where the bar is. */
    place: BarPlace;
    /** The width of the left bar. */
    width: BarWidth;
    /** The areas of Administration the person's capabilities hold (NAV-15.1). */
    areas: readonly string[];
    /** The pinned items. */
    pinned: PinnedState;
    /** The screen of the bars shown, whose item is the current one. */
    current: BarLink030["screen"] | undefined;
    /** What is done when the person asks for the other width. */
    onWidth: (width: BarWidth) => void;
    /** What Search does: Home opens with the focus in its search field. */
    onSearch: () => void;
    /** What `common.retry` of the pinned items does. */
    onRetryPinned: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const covers = $derived(properties.place === "bottom" ? { [COVERS_ATTRIBUTE]: "bottom" } : {});
  const more = $derived([
    ...moreLinks030(properties.areas).map((link) => ({ href: link.href, text: link.text })),
    ...(properties.pinned.kind === "read"
      ? properties.pinned.links.map((link) => ({ href: link.href, text: { content: link.name } }))
      : []),
  ]);
</script>

<nav
  class="bar"
  aria-label={textIn(catalog, "frame.bar.label")}
  data-place={properties.place}
  data-width={properties.place === "left" ? properties.width : undefined}
  {...covers}
>
  {#if properties.place === "left"}
    <IconButton
      text={properties.width === "collapsed" ? "frame.bar.expand" : "frame.bar.collapse"}
      icon={properties.width === "collapsed" ? "panel-left-open" : "panel-left-close"}
      onActivate={() => properties.onWidth(otherBarWidth(properties.width))}
    />
    <ul class="items">
      {#each leftLinks030(properties.areas) as link (link.screen)}
        <li class="item" data-width={properties.width}>
          {#if properties.width === "collapsed"}
            <Tooltip text={link.text} joining="names">
              {#snippet trigger()}
                <span class="collapsed">
                  <Icon name={link.icon} />
                  <span class="covering">
                    <Link
                      text={link.text}
                      href={link.href}
                      current={link.screen === properties.current}
                    />
                  </span>
                </span>
              {/snippet}
            </Tooltip>
          {:else}
            <Icon name={link.icon} />
            <Link text={link.text} href={link.href} current={link.screen === properties.current} />
          {/if}
        </li>
      {/each}
    </ul>
    <PinnedList
      state={properties.pinned}
      width={properties.width}
      onRetry={properties.onRetryPinned}
    />
  {:else}
    <ul class="items">
      <li class="item">
        <Icon name="house" />
        <Link text="screen.home" href="/" current={properties.current === "home"} />
      </li>
      <li class="item">
        <Button text="frame.search" icon="search" onActivate={properties.onSearch} />
      </li>
      <li class="item">
        <MenuButton text="frame.more" acts={more} onAct={moreAct} />
      </li>
    </ul>
  {/if}
</nav>

<style>
  .bar {
    box-sizing: border-box;
    display: flex;
    gap: var(--space-8);
    padding: var(--space-8);
    background-color: var(--color-surface-raised-1);
    color: var(--color-text);
  }

  .bar[data-place="left"] {
    flex-direction: column;
    align-items: center;
    border-inline-end: var(--stroke-1) solid var(--color-border);
  }

  .bar[data-width="collapsed"] {
    inline-size: var(--frame-bar-collapsed);
  }

  .bar[data-width="expanded"] {
    inline-size: var(--frame-bar-expanded);
    align-items: stretch;
  }

  .bar[data-place="bottom"] {
    justify-content: space-around;
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .items {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .bar[data-place="bottom"] .items {
    flex: 1;
    flex-direction: row;
    justify-content: space-around;
    align-items: center;
  }

  .item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-4);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .collapsed {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--row);
    block-size: var(--row);
  }

  .covering > :global(a) {
    position: absolute;
    inset: 0;
    overflow: hidden;
    color: transparent;
    white-space: nowrap;
  }

  .bar[data-width="expanded"] .item {
    flex-direction: row;
    gap: var(--space-8);
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-text-font-weight);
    line-height: var(--font-size-text-line-height);
  }
</style>
