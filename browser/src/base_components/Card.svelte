<!--
  Card (DSG-10.3): one item among others in a grid, with its name and its place (Home). An
  `article` named by its heading; its controls are reached by Tab. Its states: hover and focus
  inside (`border-control` around it, DSG-6.3).
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** The level of the heading of a card, under the heading of its screen (NAV-6.6). */
  type HeadingLevel = 2 | 3 | 4 | 5 | 6;

  /** The properties of a card. */
  interface Properties {
    /** Its title, which is its heading and its name. */
    title: Shown;
    /** The level of its heading. */
    level: HeadingLevel;
    /** What it holds under its title. */
    children?: Snippet;
  }

  const { title, level, children }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
</script>

<article class="ceyx-card" data-component="card" aria-labelledby={id}>
  <svelte:element this={`h${String(level)}`} class="title" {id}>
    {shownIn(catalog, title)}
  </svelte:element>
  {@render children?.()}
</article>

<style>
  .ceyx-card {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    box-sizing: border-box;
    padding: var(--space-16);
    border: var(--stroke-1) solid var(--color-border);
    border-radius: var(--radius-panel);
    background-color: var(--color-surface-raised-1);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .ceyx-card:hover,
  .ceyx-card:focus-within {
    border-color: var(--color-border-control);
  }

  .title {
    margin: 0;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }

  @media (forced-colors: active) {
    .ceyx-card:hover,
    .ceyx-card:focus-within {
      border-color: Highlight;
    }
  }
</style>
