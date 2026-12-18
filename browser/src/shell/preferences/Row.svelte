<!--
  A row of a card of the Preferences screen (NAV-14.3): from 640 px the label and its hint at the
  start and the control at the end; under 640 px the control under them, at the full width of the
  card. The control draws its own label, which names it; the row places it, so that the label and
  its control stay one component.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { catalogInUse, textIn, type Text } from "../../base_components";

  /** The properties of a row. */
  interface Properties {
    /** The hint under the label, if any. */
    hint?: Text | undefined;
    /** Whether the control is under the label, under 640 px. */
    stacked: boolean;
    /** The control, with its label. */
    children: Snippet;
  }

  const { hint, stacked, children }: Properties = $props();

  const catalog = catalogInUse();
</script>

<div
  class="row"
  data-stacked={stacked ? "" : undefined}
  data-hinted={hint === undefined ? undefined : ""}
>
  {@render children()}
  {#if hint !== undefined}
    <p class="hint">{textIn(catalog, hint)}</p>
  {/if}
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    grid-template-areas:
      "label control"
      "hint control";
    align-items: center;
    column-gap: var(--space-16);
    row-gap: var(--space-2);
    padding-block: var(--space-16);
  }

  .row + :global(.row) {
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .row[data-stacked] {
    grid-template-columns: minmax(0, 1fr);
    grid-template-areas:
      "label"
      "hint"
      "control";
  }

  .row :global(.ceyx-segmented),
  .row :global([data-component="select"]),
  .row :global([data-component="select"] > [data-part="root"]) {
    display: contents;
  }

  .row :global(.label) {
    grid-area: label;
    align-self: center;
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-text-font-weight);
    line-height: var(--font-size-text-line-height);
  }

  .row:not([data-hinted]):not([data-stacked]) :global(.label) {
    grid-row: 1 / span 2;
  }

  .row[data-hinted] :global(.label) {
    align-self: end;
  }

  .row :global(.segments),
  .row :global([data-component="select"] [data-part="control"]) {
    grid-area: control;
  }

  .row[data-stacked] :global(.segments),
  .row[data-stacked] :global([data-component="select"] [data-part="control"]) {
    margin-block-start: var(--space-8);
  }

  .row[data-stacked] :global(.segments) {
    display: flex;
  }

  .row[data-stacked] :global(.segments > *) {
    flex: auto;
    padding-inline: var(--space-8);
  }

  .row[data-stacked] :global([data-component="select"] .trigger) {
    inline-size: 100%;
  }

  .hint {
    grid-area: hint;
    align-self: start;
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>
