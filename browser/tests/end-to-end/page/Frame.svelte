<!--
  The frame of a fixture of the test page: it provides the catalog of the interface language to
  the base components and draws the fixture inside a main landmark.
-->
<script lang="ts">
  import { type Component, untrack } from "svelte";

  import { provideCatalog } from "../../../src/base_components";
  import type { Catalog } from "../../../src/texts";

  /** The properties of the frame. */
  interface Properties {
    /** The fixture drawn. */
    fixture: Component;
    /** The catalog of the interface language. */
    catalog: Catalog;
  }

  const { fixture: Fixture, catalog }: Properties = $props();

  provideCatalog(untrack(() => catalog));
</script>

<main>
  <Fixture />
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-16);
    padding: var(--space-16);
    background-color: var(--color-surface);
    color: var(--color-text);
    font-family: var(--font-family-interface);
  }

  :global(body) {
    margin: 0;
    background-color: var(--color-surface);
  }
</style>
