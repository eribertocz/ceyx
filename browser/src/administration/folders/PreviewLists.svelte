<!--
  See before doing (NAV-19.7): the three lists of what an act would change, each an `h3` with its
  count and only when it has rows: who gains access, who loses it and who changes level; a row is
  the group, the name of the folder or entry and its levels. With changes not listed, the line
  `preview.omitted`; with no change, `preview.none`.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import type { ShownPreview } from "./preview";

  /** The properties of the lists of a preview. */
  interface Properties {
    /** What the dialog shows of the preview. */
    preview: ShownPreview;
  }

  const { preview }: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="preview">
  {#each preview.lists as list (list.kind)}
    <section class="list">
      <h3 class="heading">{textIn(catalog, list.heading)}</h3>
      <ul class="rows">
        {#each list.rows as row, index (index)}
          <li class="row">
            <span class="group">{row.group}</span>
            <span>{row.name}</span>
            <span class="levels">{textIn(catalog, row.levels)}</span>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
  {#if preview.omitted !== undefined}
    <p class="line">{textIn(catalog, preview.omitted)}</p>
  {/if}
  {#if preview.none}
    <p class="line">{textIn(catalog, "preview.none")}</p>
  {/if}
</div>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    max-block-size: calc(var(--dialog-width) / 2);
    overflow-y: auto;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .heading {
    margin: 0;
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-text-line-height);
  }

  .rows {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-8);
  }

  .group {
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .levels {
    color: var(--color-text-muted);
  }

  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
