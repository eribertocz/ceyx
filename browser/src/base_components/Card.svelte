<!--
  Card (DSG-10.3, DSG-12.2, DSG-12.7): one item among others in a grid, with its name and its place
  (Home). An `article` named by its heading; its controls are reached by Tab. Its cover is a drawing
  of a dashboard, or the icon of a folder; its name leads to it, and the whole card with it; on the
  cover, the star of a favorite (NAV-21.5); beside the name, its menu. A card with no cover holds a
  part of a screen, such as a figure of Health. Its states: hover and focus inside (the second
  shadow, or `border-control` around it, DSG-6.3).
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import type { IconName } from "../icons";
  import Cover from "./Cover.svelte";
  import IconButton from "./IconButton.svelte";
  import Link from "./Link.svelte";
  import { catalogInUse, shownIn, type Shown, type Text } from "./texts";
  import Tile from "./Tile.svelte";

  /** The level of the heading of a card, under the heading of its screen (NAV-6.6). */
  type HeadingLevel = 2 | 3 | 4 | 5 | 6;

  /** The star of a card. */
  interface Star {
    /** Its name: the act a press does. */
    readonly text: Text;
    /** Whether the item is a favorite, and the star full. */
    readonly full: boolean;
    /** Adds the item to the favorites, or removes it. */
    readonly onPress: () => void;
  }

  /** What makes a card one of an item: its cover, its address, its star. */
  interface ItemCard {
    /** The address its name leads to. */
    readonly href: string;
    /** What its cover shows: the icon of a folder, or the drawing of a dashboard. */
    readonly cover:
      { readonly kind: "folder"; readonly icon: IconName } | { readonly kind: "drawing" };
    /** Its star, if it can be a favorite. */
    readonly star?: Star | undefined;
    /** Its menu. */
    readonly menu?: Snippet | undefined;
  }

  /** The properties of a card. */
  interface Properties {
    /** Its title, which is its heading and its name. */
    title: Shown;
    /** The level of its heading. */
    level: HeadingLevel;
    /** The icon before its title, when it holds a part of a screen. */
    icon?: IconName | undefined;
    /** What stands at the end of its title, or beside it on the card of an item: the chip of a state. */
    state?: Snippet | undefined;
    /** What makes it the card of an item. */
    item?: ItemCard | undefined;
    /** What it holds under its title. */
    children?: Snippet;
  }

  const { title, level, icon, state, item, children }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
</script>

{#if item === undefined}
  <article class="ceyx-card ceyx-panel part" data-component="card" aria-labelledby={id}>
    <div class="head">
      {#if icon !== undefined}<Tile {icon} />{/if}
      <svelte:element this={`h${String(level)}`} class="ceyx-heading title" {id}>
        {shownIn(catalog, title)}
      </svelte:element>
      {@render state?.()}
    </div>
    {@render children?.()}
  </article>
{:else}
  <article
    class="ceyx-card ceyx-panel ceyx-raises ceyx-presses item"
    data-component="card"
    aria-labelledby={id}
  >
    <Cover icon={item.cover.kind === "folder" ? item.cover.icon : undefined} />
    <div class="foot">
      <div class="words">
        <div class="ceyx-named">
          <svelte:element this={`h${String(level)}`} class="ceyx-text title" {id}>
            <Link text={title} href={item.href} names="card" />
          </svelte:element>
          {@render state?.()}
        </div>
        {@render children?.()}
      </div>
      {#if item.star !== undefined}
        <span class="star">
          <IconButton
            text={item.star.text}
            icon="star"
            emphasis="quiet"
            tooltip="end"
            full={item.star.full}
            onActivate={item.star.onPress}
          />
        </span>
      {/if}
      {#if item.menu !== undefined}
        <span class="menu">{@render item.menu()}</span>
      {/if}
    </div>
  </article>
{/if}

<style>
  .ceyx-card {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .part {
    gap: var(--space-16);
    padding: var(--space-24);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-12);
    min-block-size: calc(var(--space-32) + var(--space-8));
  }

  .title {
    min-inline-size: 0;
  }

  .head > .title {
    flex: 1 1 min-content;
    min-inline-size: min-content;
    overflow-wrap: break-word;
  }

  .foot {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-4);
    padding-block: var(--space-12);
    padding-inline: var(--space-16) var(--space-8);
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  /* The star and the menu come after the link that covers the card, so they are over it. */
  .star,
  .menu {
    position: relative;
    display: inline-flex;
  }

  .star {
    position: absolute;
    inset-block-start: var(--space-8);
    inset-inline-end: var(--space-8);
  }
</style>
