<!--
  The detail window, one design for every type (VIS-8.1, UXQ-3.6): a heading, then one row for each
  figure with its mark, its name and its exact value. It stands beside what it tells of, never over it
  and always whole in the window of the browser (VIS-8.3). Names of the data are in their own
  direction (DSG-4.8).
-->
<script lang="ts" module>
  /** A row of the window. */
  export interface DetailRow {
    /** The name of the figure. */
    readonly name: string;
    /** The ranges of dates its name has, none of which breaks in two lines. */
    readonly ranges?: readonly string[] | undefined;
    /** Its exact value. */
    readonly value: string;
    /** What is said beside it, such as that its period is in progress. */
    readonly note?: string | undefined;
    /** Whether it has the mark of its series. */
    readonly isMarked?: boolean;
  }
</script>

<script lang="ts">
  import RangedText from "./RangedText.svelte";
  import { tooltipPlace, type Box as Place } from "../../base_components/catalog/tooltip-place";

  /** The properties of the window. */
  interface Properties {
    /** What names it, for what it describes. */
    id: string;
    /** Whether it shows. */
    isShown: boolean;
    /** Its heading. */
    heading: string;
    /** What is said under its heading, such as the description of what it tells of. */
    text?: string | undefined;
    /** Its rows. */
    rows: readonly DetailRow[];
    /** What is said under its rows, such as the range of a trend. */
    foot?: string | undefined;
    /** The box it stands beside, in the window of the browser. */
    beside: () => Place | undefined;
  }

  const { id, isShown, heading, text, rows, foot, beside }: Properties = $props();

  let detail: HTMLElement | undefined = $state.raw();
  let place = $state.raw({ left: 0, top: 0 });

  /** Puts the window beside what it tells of, whatever scrolls. */
  function stand(): void {
    const box = beside();
    if (detail === undefined || box === undefined) {
      return;
    }
    const size = { width: detail.offsetWidth, height: detail.offsetHeight };
    place = tooltipPlace(box, size, { width: innerWidth, height: innerHeight }, "start");
  }

  $effect(() => {
    if (!isShown) {
      return undefined;
    }
    stand();
    addEventListener("scroll", stand, { passive: true, capture: true });
    addEventListener("resize", stand);
    return () => {
      removeEventListener("resize", stand);
      removeEventListener("scroll", stand, { capture: true });
    };
  });
</script>

<div
  class="ceyx-layer ceyx-grows detail"
  role="tooltip"
  {id}
  hidden={!isShown}
  style:left={`${String(place.left)}px`}
  style:top={`${String(place.top)}px`}
  bind:this={detail}
>
  <p class="heading"><bdi dir="auto">{heading}</bdi></p>
  {#if text !== undefined}<p class="text"><bdi dir="auto">{text}</bdi></p>{/if}
  {#each rows as { name, ranges, value, note, isMarked = false }, index (index)}
    <p class="row">
      {#if isMarked}<span class="mark" aria-hidden="true"></span>{/if}
      <span class="name">
        <bdi dir="auto"><RangedText text={name} {ranges} /></bdi>{#if note !== undefined}<span
            class="note"
          >
            {note}
          </span>{/if}
      </span>
      <strong class="value">{value}</strong>
    </p>
  {/each}
  {#if foot !== undefined}<p class="text">{foot}</p>{/if}
</div>

<style>
  .detail {
    position: fixed;
    display: grid;
    gap: var(--space-4);
    inline-size: max-content;
    max-inline-size: min(calc(var(--frame-bar-expanded) * 1.5), 100vi - var(--space-16));
    padding-block: var(--space-8);
    padding-inline: var(--space-12);
    border-radius: var(--radius-control);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
    overflow-wrap: anywhere;
  }

  .detail[hidden] {
    display: none;
  }

  .heading,
  .text,
  .row {
    margin: 0;
  }

  .text {
    max-inline-size: 48ch;
  }

  .heading {
    color: var(--color-text-muted);
    font-weight: var(--font-size-label-font-weight);
  }

  .row {
    display: flex;
    align-items: baseline;
    gap: var(--space-8);
  }

  .mark {
    flex: none;
    align-self: center;
    inline-size: var(--space-8);
    block-size: var(--space-8);
    border-radius: var(--radius-full);
    background-color: var(--color-chart-ceyx-1);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
  }

  .note {
    display: inline-block;
    margin-inline-start: var(--space-8);
    color: var(--color-text-muted);
  }

  .value {
    font-weight: var(--font-size-panel-title-font-weight);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  @media (forced-colors: active) {
    .mark {
      background-color: CanvasText;
    }
  }
</style>
