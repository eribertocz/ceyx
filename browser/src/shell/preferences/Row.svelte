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
    <p class="hint ceyx-second">{textIn(catalog, hint)}</p>
  {/if}
</div>

<style>
  .row {
    display: grid;
    /* The label keeps a third of the row whatever the control asks for. */
    grid-template-columns: minmax(0, 1fr) fit-content(66%);
    grid-template-areas:
      "label control"
      "hint control";
    align-items: center;
    column-gap: var(--space-24);
    row-gap: var(--space-2);
    padding-block: var(--space-16);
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

  .row :global([data-part="label"]) {
    grid-area: label;
    align-self: center;
    overflow-wrap: anywhere;
  }

  .row:not([data-hinted]):not([data-stacked]) :global([data-part="label"]) {
    grid-row: 1 / span 2;
  }

  .row[data-hinted] :global([data-part="label"]) {
    align-self: end;
  }

  .row :global(.ceyx-segments),
  .row :global([data-component="select"] [data-part="control"]) {
    grid-area: control;
  }

  .row[data-stacked] :global(.ceyx-segments),
  .row[data-stacked] :global([data-component="select"] [data-part="control"]) {
    margin-block-start: var(--space-8);
  }

  .row[data-stacked] :global(.ceyx-segments) {
    display: flex;
  }

  .row[data-stacked] :global(.ceyx-segments > *) {
    flex: auto;
    padding-inline: var(--space-8);
  }

  .hint {
    grid-area: hint;
    align-self: start;
  }
</style>
