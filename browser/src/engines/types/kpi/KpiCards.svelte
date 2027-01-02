<!--
  The cards of a panel (KPI-1.11, KPI-1.13): they are drawn with every part, measured, and arranged
  together before the page is painted, so that their titles, values and trends align; again when their
  room, their data or the typeface changes.
-->
<script lang="ts">
  import { flushSync, untrack } from "svelte";

  import type { MenuEntry } from "../../../base_components/menu";
  import type { Writing } from "../../../design_layer";
  import {
    SIZE_CLASSES,
    sizeClassOf,
    type Box,
    type Room,
    type SizeClass,
  } from "../../panel/size_class";
  import type { KpiData } from "./card";
  import { arrange, columnsOf, standsBeside, type Arrangement } from "./fit";
  import { gridShape } from "./grid_shape";
  import KpiCard from "./KpiCard.svelte";
  import KpiLight from "./KpiLight.svelte";
  import { isCutIn, measureCard } from "./measure";
  import type { KpiOptions } from "./options";
  import { sharedExtents } from "./scale";
  import { readCard } from "./sentence";
  import { momentOf, shownCard } from "./shown";

  /** The properties of the cards. */
  interface Properties {
    /** What they are given. */
    data: KpiData;
    /** The room they have. */
    room: Room;
    /** The options of the panel. */
    options: KpiOptions;
    /** The other acts of the menu of a value. */
    menu: readonly MenuEntry[];
    /** Does an act of the menu of the value of the card `card`. */
    onAct: (value: string, card: string) => void;
    /** Asks again for what failed. */
    onRetry: () => void;
    /** How their figures are written. */
    writing: Writing;
  }

  const { data, room, options, menu, onAct, onRetry, writing }: Properties = $props();

  /** The space around the parts of a card of each class, in CSS px. */
  const AROUND: Readonly<Record<SizeClass, number>> = {
    large: 24,
    medium: 24,
    small: 16,
    very_small: 12,
  };

  let title: HTMLElement | undefined = $state.raw();
  let heading = $state(0);
  let grid: HTMLElement | undefined = $state.raw();
  let arrangement: Arrangement | undefined = $state.raw();
  let isMeasured = $state(true);
  let cut: readonly boolean[] = $state.raw([]);

  const shown = $derived(data.cards.map((card) => shownCard(card, options, writing)));
  const reads = $derived(
    shown.map((card, place) => {
      const source = data.cards[place];
      const trend = source?.trend?.ok === true ? source.trend.part : undefined;
      // Figures that are not current say from when they are, whatever the card shows (UXQ-7.4).
      const moment = room.isCurrent ? undefined : source && momentOf(source, writing);
      const read = moment === undefined ? card : { ...card, dataAsOf: moment };
      return readCard(read, trend, writing, arrangement?.isShort[place]);
    }),
  );
  const extents = $derived(sharedExtents(data, options.trendScale));
  const isGrid = $derived(data.cards.length > 1);

  /** The rank of the size class of `box`, the highest first. */
  function rankOf(box: Box): number {
    return SIZE_CLASSES.indexOf(sizeClassOf(box));
  }

  const inner = $derived({ width: room.box.width, height: room.box.height - heading });
  const shape = $derived(gridShape(data.cards.length, inner, rankOf));
  const cell = $derived({
    width: Math.floor(inner.width / shape.columns),
    height: Math.floor(inner.height / shape.rows),
  });
  const sizeClass = $derived(isGrid ? sizeClassOf(cell) : room.sizeClass);
  const whole = $derived(isGrid ? cell : room.whole);
  const around = $derived(AROUND[sizeClass]);
  const content = $derived({
    width: cell.width - around * 2,
    height: cell.height - around * 2,
  });
  const drawsTrend = $derived(
    shown.some(({ trend }) => trend?.kind === "drawn" && trend.marks !== undefined),
  );
  const columns = $derived(
    columnsOf(content.width, drawsTrend && sizeClass !== "very_small" && standsBeside(cell)),
  );

  /** How far the light of a highlighted panel goes: to the trend, which it never reaches (KPI-2.2). */
  const light = $derived.by(() => {
    const trend = arrangement?.trend;
    if (arrangement === undefined || trend === undefined) {
      return { height: "100%" };
    }
    return arrangement.isWide
      ? { height: "100%", width: `${String(cell.width - trend.width)}px`, side: "start" as const }
      : { height: `${String(heading + cell.height - trend.height)}px` };
  });

  /** Draws every part, measures them and arranges the cards, all before the page is painted. */
  function fit(): void {
    if (grid === undefined) {
      return;
    }
    if (!isMeasured) {
      isMeasured = true;
      flushSync();
    }
    const cards = [...grid.querySelectorAll<HTMLElement>("[data-card]")];
    const measured = cards.flatMap((card, place) => {
      const says = shown[place];
      return says === undefined ? [] : [measureCard(card, says)];
    });
    cut = cards.map(isCutIn);
    arrangement = arrange({
      cards: measured,
      whole,
      room: content,
      around,
      sizeClass,
      hideOrder: options.hideOrder,
    });
    isMeasured = false;
  }

  $effect(() => {
    heading = title?.offsetHeight ?? 0;
  });

  $effect(() => {
    // What the arrangement depends on.
    void [shown, content, whole, sizeClass, options];
    untrack(fit);
  });

  $effect(() => {
    // Text drawn in another typeface until its own came measures something else.
    const { fonts } = document as { readonly fonts?: FontFaceSet };
    fonts?.addEventListener("loadingdone", fit);
    return () => {
      fonts?.removeEventListener("loadingdone", fit);
    };
  });
</script>

{#if options.background === "highlighted" && !room.isDimmed}<KpiLight {...light} />{/if}
{#if isGrid && data.title !== undefined}
  <h3 class="heading" data-background={options.background} bind:this={title}>
    <bdi dir="auto">{data.title}</bdi>
  </h3>
{/if}
<div
  class="grid ceyx-arrives"
  data-background={options.background}
  data-measured={arrangement === undefined ? undefined : ""}
  style:grid-template-columns={`repeat(${String(shape.columns)}, minmax(0, 1fr))`}
  style:grid-auto-rows={`${String(cell.height)}px`}
  bind:this={grid}
>
  {#each data.cards as card, place (card.id)}
    {@const says = shown[place]}
    {@const read = reads[place]}
    {#if says !== undefined && read !== undefined}
      <div
        class="cell"
        data-first={place % shape.columns === 0 ? "" : undefined}
        data-top={place < shape.columns ? "" : undefined}
        style:padding={`${String(around)}px`}
      >
        <KpiCard
          source={card}
          card={says}
          {read}
          {arrangement}
          {isMeasured}
          {columns}
          {around}
          {place}
          isCut={cut[place] === true}
          {options}
          extent={extents[place]}
          isDimmed={room.isDimmed}
          {menu}
          onAct={(value) => onAct(value, card.id)}
          {onRetry}
          {writing}
        />
      </div>
    {/if}
  {/each}
</div>

<style>
  .heading {
    position: relative;
    display: flex;
    flex: none;
    align-items: end;
    box-sizing: border-box;
    min-block-size: var(--panel-header);
    margin: 0;
    padding-inline: var(--space-16);
    overflow: hidden;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
    white-space: nowrap;
  }

  .heading[data-background="highlighted"] {
    color: var(--color-hero-text);
  }

  .grid {
    position: relative;
    display: grid;
    min-block-size: 0;
  }

  /* Nothing is seen before it has its place. */
  .grid:not([data-measured]) {
    visibility: hidden;
  }

  .cell {
    position: relative;
    display: grid;
    box-sizing: border-box;
    min-inline-size: 0;
    min-block-size: 0;
  }

  /* A line between two cards, never at an edge. */
  .cell:not([data-first])::before,
  .cell:not([data-top])::after {
    content: "";
    position: absolute;
    background-color: var(--color-border);
  }

  .grid[data-background="highlighted"] > .cell::before,
  .grid[data-background="highlighted"] > .cell::after {
    background-color: color-mix(in srgb, var(--color-hero-text) 18%, transparent);
  }

  .cell:not([data-first])::before {
    inset-block: var(--space-16);
    inset-inline-start: 0;
    inline-size: var(--stroke-1);
  }

  .cell:not([data-top])::after {
    inset-block-start: 0;
    inset-inline: var(--space-16);
    block-size: var(--stroke-1);
  }
</style>
