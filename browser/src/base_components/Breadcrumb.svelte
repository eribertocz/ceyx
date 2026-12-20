<!--
  Breadcrumb (DSG-10.3): where the open folder lies in the tree. A `navigation` landmark named
  `component.breadcrumb`, holding a list of Links, `chevron-right` between folders (DSG-10.7); the
  last item is text with `aria-current="page"`. Under 640 px (DSG-5.6), only the Link to the
  parent.
-->
<script lang="ts">
  import { widthOf } from "../design_layer";
  import { Icon } from "../icons";
  import { breadcrumbItems, type PathFolder } from "./catalog/breadcrumb";
  import Link from "./Link.svelte";
  import { catalogInUse, shownIn, textIn, type Shown } from "./texts";

  /** The properties of a breadcrumb. */
  interface Properties {
    /** The folders of the path, the root first and the open folder last. */
    path: readonly PathFolder<Shown>[];
  }

  const { path }: Properties = $props();

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  const items = $derived(breadcrumbItems(path, widthOf(viewportWidth) === "narrow"));
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<nav
  class="ceyx-breadcrumb"
  data-component="breadcrumb"
  aria-label={textIn(catalog, "component.breadcrumb")}
>
  <ol>
    {#each items.links as folder, index (folder.href)}
      <li>
        {#if index > 0}<Icon name="chevron-right" size={16} />{/if}
        <Link text={folder.name} href={folder.href} />
      </li>
    {/each}
    {#if items.current !== undefined}
      <li>
        {#if items.links.length > 0}<Icon name="chevron-right" size={16} />{/if}
        <span class="current" aria-current="page">{shownIn(catalog, items.current.name)}</span>
      </li>
    {/if}
  </ol>
</nav>

<style>
  ol {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-4);
  }

  .current {
    padding-inline: var(--space-4);
  }
</style>
