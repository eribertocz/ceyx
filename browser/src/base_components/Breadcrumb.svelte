<!--
  Breadcrumb (DSG-10.3): where the open folder lies in the tree. A `navigation` landmark named
  `component.breadcrumb`, holding a list of Links, `chevron-right` between folders (DSG-10.7); the
  last item is text with `aria-current="page"`. Under 640 px (DSG-5.6), only the Link to the
  parent; and so in the top bar, where it stands on one line, when the whole path does not fit in its
  own room (NAV-21.1). It asks for the room of the whole path whatever its form, so that it does not
  go back and forth between the two.
-->
<script lang="ts">
  import { widthOf } from "../design_layer";
  import { Icon } from "../icons";
  import { breadcrumbItems, type PathFolder } from "./catalog/breadcrumb";
  import Link from "./Link.svelte";
  import { onceDrawnAndResized } from "./resized";
  import { catalogInUse, shownIn, textIn, type Shown } from "./texts";

  /** The properties of a breadcrumb. */
  interface Properties {
    /** The folders of the path, the root first and the open folder last. */
    path: readonly PathFolder<Shown>[];
    /** Whether the place lies under others, whose links may come after its name. */
    nested?: boolean;
    /** Whether it stands on one line, in a bar, and gives up its path without room for it. */
    inBar?: boolean;
  }

  const { path, nested = false, inBar = false }: Properties = $props();

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let own: HTMLElement | null = $state(null);
  let whole: HTMLElement | null = $state(null);
  /** Whether the whole path fits in the bar. */
  let fits = $state(true);
  const items = $derived(breadcrumbItems(path, widthOf(viewportWidth) === "narrow" || !fits));

  // It is measured before the first painting: no path is seen in the wrong form.
  $effect(() => {
    const [room, copy] = [own, whole];
    if (room === null || copy === null) {
      fits = true;
      return undefined;
    }
    return onceDrawnAndResized([room, copy], () => {
      // By their ends, as the copy starts before the room; a hundredth of a pixel is no lack.
      fits = copy.getBoundingClientRect().right <= room.getBoundingClientRect().right + 0.01;
    });
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<nav
  class="ceyx-breadcrumb"
  data-component="breadcrumb"
  data-in-bar={inBar ? "" : undefined}
  aria-label={textIn(catalog, "component.breadcrumb")}
  bind:this={own}
>
  {#if inBar}
    <span class="whole" aria-hidden="true" bind:this={whole}>
      {#each path as folder, index (folder.href)}
        <span
          class={index === path.length - 1 ? "step ceyx-copied ceyx-strong" : "step ceyx-copied"}
          data-first={index === 0 ? "" : undefined}
          data-text={shownIn(catalog, folder.name)}
        ></span>
      {/each}
    </span>
  {/if}
  <ol class:nested>
    {#each items.links as folder, index (folder.href)}
      <li>
        {#if index > 0}<Icon name="chevron-right" size={16} />{/if}
        <Link text={folder.name} href={folder.href} names="path" />
      </li>
    {/each}
    {#if items.current !== undefined}
      {#key items.links.length}
        <li>
          {#if items.links.length > 0}<Icon name="chevron-right" size={16} />{/if}
          <span class="current ceyx-strong" aria-current="page">
            {shownIn(catalog, items.current.name)}
          </span>
        </li>
      {/key}
    {/if}
  </ol>
</nav>

<style>
  ol {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    /* The first name, whose link has room around it, starts where the page does. */
    margin: 0 0 0 calc(var(--space-4) * -1);
    padding: 0;
    list-style: none;
    color: var(--color-text-muted);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-table-value-font-size);
    line-height: var(--font-size-table-value-line-height);
  }

  /* As high with the place alone as with the links that lead to it (UXQ-1.2). */
  .nested {
    min-block-size: var(--row-comfortable);
  }

  li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-4);
  }

  li:last-child {
    min-inline-size: 0;
  }

  [data-in-bar] {
    min-inline-size: 0;
  }

  [data-in-bar] ol {
    flex-wrap: nowrap;
  }

  [data-in-bar] li {
    min-inline-size: 0;
  }

  /* The whole path on one line, never seen, as wide as it is drawn: what the bar gives room for. */
  .whole {
    display: flex;
    inline-size: max-content;
    margin-inline-start: calc(var(--space-4) * -1);
    block-size: 0;
    overflow: hidden;
    visibility: hidden;
    font-size: var(--font-size-table-value-font-size);
    white-space: nowrap;
  }

  .step {
    padding-inline: var(--space-4);
  }

  /* The chevron before it, and the gaps around that. */
  .step:not([data-first]) {
    padding-inline-start: calc(var(--space-2) + var(--icon-16) + var(--space-4) * 2);
  }

  .current {
    overflow: hidden;
    color: var(--color-text);
    text-overflow: ellipsis;
    white-space: nowrap;
    padding-inline: var(--space-4);
  }
</style>
