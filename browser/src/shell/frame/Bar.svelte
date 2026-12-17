<!--
  The bar of the frame (NAV-2.1, NAV-2.3, NAV-2.7): a `navigation` landmark of links. On the left
  it is `frame.bar.collapsed` wide and expands to `frame.bar.expanded` on request; at the bottom it
  stays clear of the focused element (DSG-5.7). In 0.2.0 it holds Home alone, and More is absent.
-->
<script lang="ts">
  import { COVERS_ATTRIBUTE, IconButton, Link, catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import { BAR_ITEMS, otherBarWidth, type BarPlace, type BarWidth } from "./bars";

  /** The properties of the bar. */
  interface Properties {
    /** Where the bar is. */
    place: BarPlace;
    /** The width of the left bar. */
    width: BarWidth;
    /** What is done when the person asks for the other width. */
    onWidth: (width: BarWidth) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const covers = $derived(properties.place === "bottom" ? { [COVERS_ATTRIBUTE]: "bottom" } : {});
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
  {/if}
  <ul class="items">
    {#each BAR_ITEMS as item (item.href)}
      <li class="item">
        <Icon name={item.icon} />
        <Link text={item.text} href={item.href} />
      </li>
    {/each}
  </ul>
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
    flex-direction: row;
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

  .bar[data-width="expanded"] .item {
    flex-direction: row;
    gap: var(--space-8);
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-text-font-weight);
    line-height: var(--font-size-text-line-height);
  }
</style>
