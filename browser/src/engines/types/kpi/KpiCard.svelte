<!--
  One card (KPI-2.1): its parts one under the other, those `fit.ts` says it has room for, or in two
  columns when it is wide. What is seen is not read twice: a screen reader reads the sentence of the
  card, the name of its value, and then what the sentence has no clause for (KPI-1.14). Every exact
  value is in one detail window, on the pointer and on the focus (KPI-1.22).
-->
<script lang="ts">
  import type { MenuEntry } from "../../../base_components/menu";
  import type { Writing } from "../../../design_layer";
  import type { Extent } from "../../own/sparkline";
  import DetailWindow from "../../panel/DetailWindow.svelte";
  import { Held } from "../../panel/held.svelte";
  import type { KpiCard } from "./card";
  import { detailRows } from "./details";
  import type { Arrangement, Slot } from "./fit";
  import KpiBeside from "./KpiBeside.svelte";
  import KpiContext from "./KpiContext.svelte";
  import KpiHead from "./KpiHead.svelte";
  import "./look.css";
  import type { KpiOptions } from "./options";
  import type { ReadCard } from "./sentence";
  import type { ShownCard } from "./shown";

  /** The properties of a card. */
  interface Properties {
    /** What it was given. */
    source: KpiCard;
    /** What it says. */
    card: ShownCard;
    /** How it is read. */
    read: ReadCard;
    /** How it is arranged; none before it was measured for the first time. */
    arrangement: Arrangement | undefined;
    /** Whether it is being measured, with every part in the page. */
    isMeasured: boolean;
    /** Whether it has two columns while it is measured, and the width of each. */
    columns: readonly number[];
    /** The space around its parts, which its trend crosses. */
    around: number;
    /** Its place in its grid. */
    place: number;
    /** Whether a name of it is cut. */
    isCut: boolean;
    /** The options of its panel. */
    options: KpiOptions;
    /** The scale of its trend, when it shares it. */
    extent: Extent | undefined;
    /** Whether its figures are the ones before a new answer. */
    isDimmed: boolean;
    /** The other acts of the menu of its value. */
    menu: readonly MenuEntry[];
    /** Does an act of that menu. */
    onAct: (value: string) => void;
    /** Asks again for what failed. */
    onRetry: () => void;
    /** How its figures are written. */
    writing: Writing;
  }

  const {
    source,
    card,
    read,
    arrangement,
    isMeasured,
    columns,
    around,
    place,
    isCut,
    options,
    extent,
    isDimmed,
    menu,
    onAct,
    onRetry,
    writing,
  }: Properties = $props();

  const id = $props.id();
  const held = new Held();
  let figures: HTMLElement | undefined = $state.raw();
  let pointed: Element | undefined = $state.raw();

  const isShort = $derived(arrangement?.isShort[place] === true);
  const isWide = $derived(
    isMeasured || arrangement === undefined ? columns.length > 1 : arrangement.isWide,
  );
  const rows = $derived(detailRows(card, { isShort, isCut }, writing));
  const description = $derived(options.showsDescription ? undefined : card.description);
  const range = $derived(card.trend?.kind === "drawn" ? card.trend.caption : undefined);
  const hasDetail = $derived(rows.length > 0 || description !== undefined || range !== undefined);

  /** Whether the part `slot` is in the page: all of them while the card is measured. */
  function has(slot: Slot): boolean {
    return isMeasured || arrangement?.shows.has(slot) === true;
  }

  /** What of the card the pointer is on: a figure that is rounded, a name that is cut. */
  function figureOf(target: EventTarget | null): Element | undefined {
    const found = target instanceof Element ? target.closest("[data-exact], [role=tooltip]") : null;
    return found ?? undefined;
  }

  function onPointer(event: PointerEvent): void {
    const figure = figureOf(event.target);
    if (figure !== undefined && !figure.matches("[role=tooltip]")) {
      pointed = figure;
    }
    held.on(figure === undefined ? "leave" : "enter");
  }

  /** The box the detail window stands beside: the figure pointed at, or the value. */
  function beside(): DOMRect | undefined {
    return (pointed ?? figures?.querySelector("[data-part='value']"))?.getBoundingClientRect();
  }
</script>

{#snippet foot()}
  {#if card.note !== undefined && has("note")}
    <p class="kpi-card-slot kpi-card-note" data-slot="note" aria-hidden="true">
      <bdi dir="auto">{card.note}</bdi>
    </p>
  {/if}
  {#if card.dataAsOf !== undefined && has("data_as_of")}
    <p class="kpi-card-slot kpi-card-caption" data-slot="data_as_of" aria-hidden="true">
      {card.dataAsOf}
    </p>
  {/if}
{/snippet}

<article
  class="kpi-card-card"
  data-card
  data-dimmed={isDimmed ? "" : undefined}
  data-background={options.background}
>
  <div
    class="kpi-card-figures"
    data-wide={isWide ? "" : undefined}
    role="presentation"
    bind:this={figures}
    onpointerover={onPointer}
    onpointerleave={() => held.on("leave")}
    onfocusin={(event) => {
      if (event.target instanceof Element && event.target.matches("[data-part='value']")) {
        pointed = undefined;
        held.on("focus");
      }
    }}
    onfocusout={() => held.on("blur")}
    onclick={() => held.on("press")}
  >
    <div
      class="kpi-card-column"
      style:inline-size={isWide ? `${String(columns[0] ?? 0)}px` : undefined}
    >
      <KpiHead
        {card}
        {read}
        source={source.value.ok ? source.value.part : undefined}
        describedBy={hasDetail ? `${id}-detail` : undefined}
        size={arrangement?.size ?? "figure"}
        {isShort}
        isTight={arrangement?.isTight === true}
        showsDescription={options.showsDescription}
        hasIcon={isMeasured || arrangement?.hasIcon === true}
        hasStatusIcon={arrangement?.status === "icon"}
        {isCut}
        acts={menu}
        {onAct}
        {has}
        {onRetry}
        {writing}
      />
      <KpiContext {card} {has} {onRetry} {writing} />
      {@render foot()}
    </div>
    <div
      class="kpi-card-column"
      style:inline-size={isWide ? `${String(columns[1] ?? 0)}px` : undefined}
    >
      <KpiBeside {card} {arrangement} {around} {options} {extent} {has} {onRetry} {writing} />
    </div>
    {#if hasDetail}
      <DetailWindow
        id={`${id}-detail`}
        isShown={held.isShown}
        heading={card.title}
        text={description}
        {rows}
        foot={range}
        {beside}
      />
    {/if}
  </div>
</article>
