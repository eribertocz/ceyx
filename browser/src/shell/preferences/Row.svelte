<!--
  A row of a card of the Preferences screen (NAV-14.3): from 640 px the label and its hint at the
  start and the control at the end; under 640 px, or where the label or its hint would take more than
  two lines beside it, the control under them, at the full width of the card. The control draws its own label, which names it; the row places it, so that the label and
  its control stay one component.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { catalogInUse, textIn, type Text } from "../../base_components";
  import { followBeside } from "./beside";

  /** The properties of a row. */
  interface Properties {
    /** The hint under the label, if any. */
    hint?: Text | undefined;
    /** Whether the control is under the label whatever the room, under 640 px. */
    stacked: boolean;
    /** The control, with its label. */
    children: Snippet;
  }

  const { hint, stacked, children }: Properties = $props();

  const catalog = catalogInUse();
  let row: HTMLElement | null = $state(null);
  let room: HTMLElement | null = $state(null);

  $effect(() => {
    const [element, own] = [row, room];
    return element === null || own === null || stacked ? undefined : followBeside(element, own);
  });
</script>

<div
  class="row"
  data-stacked={stacked ? "" : undefined}
  data-hinted={hint === undefined ? undefined : ""}
  bind:this={row}
>
  <span class="room" aria-hidden="true" bind:this={room}>
    <span
      class="ceyx-copied ceyx-second"
      data-text={hint === undefined ? "" : textIn(catalog, hint)}
    ></span>
  </span>
  {@render children()}
  {#if hint !== undefined}
    <p class="hint ceyx-second">{textIn(catalog, hint)}</p>
  {/if}
</div>

<style>
  .row {
    position: relative;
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

  /* As wide as the row, and in it its hint on one line, neither of them seen: what tells of a change. */
  .room {
    position: absolute;
    inline-size: 100%;
    block-size: 0;
    overflow: hidden;
    visibility: hidden;
  }

  .room > span {
    position: absolute;
    white-space: nowrap;
  }

  .hint {
    grid-area: hint;
    align-self: start;
  }
</style>
