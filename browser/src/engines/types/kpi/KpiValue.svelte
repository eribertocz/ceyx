<!--
  The value of a card (KPI-1.6, KPI-1.7, KPI-1.9, KPI-1.22): the figure and its unit, in the size that
  fits. It is what a screen reader reads the card by: its name is the sentence of the card (KPI-1.14).
  A press opens the menu of the value, whose act "Copy value" copies it; the press itself copies
  nothing. The menu is made when it is first opened.
-->
<script lang="ts">
  import { voiceInUse } from "../../../base_components";
  import { afterPaint } from "../../../base_components/after_paint.svelte";
  import { firstMenuValue, type MenuEntry } from "../../../base_components/menu";
  import { figureChanges } from "../../../base_components/movement";
  import type { Writing } from "../../../design_layer";
  import { COPY_VALUE, copiedFigure, putOn } from "./copy";
  import type { ShownFigure } from "./figures";
  import { wordsOf } from "./figures";
  import type { ValueSize } from "./fit";
  import type { KpiFigure } from "./card";
  import type { ShownValue } from "./shown";

  /** The properties of the value. */
  interface Properties {
    /** What it says. */
    value: Exclude<ShownValue, { readonly kind: "missing" }>;
    /** Its figure, for the copy; none when it has no value. */
    source?: KpiFigure | undefined;
    /** The sentence of the card. */
    sentence: string;
    /** What describes it, while its detail window has something to say. */
    describedBy?: string | undefined;
    /** Its size. */
    size: ValueSize;
    /** Whether it is in its short form. */
    isShort: boolean;
    /** Whether its unit goes under it, as one line does not hold both. */
    isTight: boolean;
    /** The other acts of its menu. */
    acts: readonly MenuEntry[];
    /** Does the act named `value`. */
    onAct: (value: string) => void;
    /** How its figures are written. */
    writing: Writing;
  }

  const {
    value,
    source,
    sentence,
    describedBy,
    size,
    isShort,
    isTight,
    acts,
    onAct,
    writing,
  }: Properties = $props();

  const say = voiceInUse();
  const id = $props.id();
  let holder: HTMLElement | null = $state(null);
  let isOpen = $state(false);
  let highlighted: string | null = $state(null);
  let MenuItems: typeof import("../../../base_components/opened").MenuItems | undefined =
    $state.raw();
  let isAsked = false;

  const exact = $derived(source?.figure.exact);
  const entries = $derived(exact === undefined ? acts : [COPY_VALUE, ...acts]);

  /** What is shown of `figure`. */
  function writtenOf({ whole, short }: ShownFigure) {
    return isShort ? (short ?? whole) : whole;
  }

  const whole = $derived(value.kind === "figure" ? value.figure.whole.text : "");
  const written = $derived(value.kind === "figure" ? writtenOf(value.figure) : undefined);

  /** Makes the menu once the answer to the press is seen; a chunk that fails is asked for again. */
  function make(): void {
    if (isAsked) {
      return;
    }
    isAsked = true;
    afterPaint(() => {
      import("../../../base_components/opened").then(
        (chunk) => (MenuItems = chunk.MenuItems),
        () => {
          isAsked = false;
          isOpen = false;
        },
      );
    });
  }

  /** Whether the menu is seen: it is open some moments before it is drawn. */
  function isMenuSeen(): boolean {
    const menu = holder?.querySelector<HTMLElement>("[role='menu']");
    return isOpen && menu !== null && menu !== undefined && !menu.hidden;
  }

  /**
   * A press of the keys that comes when the menu is seen and the focus is still on its way to it is for
   * the entry it has marked, and does not close the menu: it does the act of that entry.
   */
  function actMarked(): boolean {
    const marked = entries.find((entry) => "value" in entry && entry.value === highlighted);
    if (marked === undefined || !("value" in marked) || marked.disabled === true || !isMenuSeen()) {
      return false;
    }
    isOpen = false;
    act(marked.value);
    return true;
  }

  function onClick(event: MouseEvent): void {
    if (event.detail === 0 && actMarked()) {
      return;
    }
    isOpen = !isOpen && entries.length > 0;
    highlighted = isOpen && event.detail === 0 ? firstMenuValue(entries) : null;
    make();
  }

  async function copy(): Promise<void> {
    if (exact === undefined || written === undefined) {
      return;
    }
    if (await putOn(navigator.clipboard, copiedFigure(exact, written.text, writing.formats))) {
      say("common.copied");
    }
  }

  function act(name: string): void {
    if (name === COPY_VALUE.value) {
      void copy();
    } else {
      onAct(name);
    }
  }
</script>

<span class="holder" bind:this={holder}>
  <button
    id={`${id}-value`}
    type="button"
    class="value"
    data-size={size}
    data-tight={isTight ? "" : undefined}
    data-part="value"
    data-exact=""
    aria-label={sentence}
    aria-describedby={describedBy}
    aria-haspopup="menu"
    aria-expanded={isOpen}
    onclick={onClick}
    onpointerdown={make}
  >
    {#if written === undefined}
      <span class="figure">—</span>
      <span class="unit words kpi-quiet">{wordsOf(writing, "kpi.no_value")}</span>
    {:else}
      <span class="figure" use:figureChanges={{ value: whole, text: written.text }}>
        {#each written.parts as { kind, text }, index (index)}<span
            class={kind === "unit" ? "unit kpi-quiet" : undefined}
          >
            {text}
          </span>{/each}
      </span>
    {/if}
  </button>
  {#if MenuItems !== undefined}
    <MenuItems
      button={`${id}-value`}
      place={holder}
      id={`${id}-menu`}
      open={isOpen}
      onOpen={(next) => (isOpen = next)}
      bind:highlighted
      side="start"
      acts={entries}
      onAct={act}
    />
  {/if}
</span>

<style>
  .holder {
    display: inline-flex;
    max-inline-size: 100%;
  }

  .value {
    position: relative;
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-8);
    min-inline-size: var(--space-24);
    min-block-size: var(--space-24);
    margin: 0;
    padding: 0;
    border: 0;
    border-radius: var(--radius-mark);
    background-color: transparent;
    color: inherit;
    font-family: var(--font-family-interface);
    text-align: start;
    cursor: pointer;
  }

  /* The box of the value is that of its text, with no space of its own: the ring leaves it. */
  .value:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--space-4);
  }

  .figure {
    font-size: var(--font-size-figure-font-size);
    font-weight: var(--font-size-figure-font-weight);
    font-variant-numeric: tabular-nums;
    /* The space before a small unit is that of its size, not that of the figure. */
    word-spacing: calc(var(--space-2) * -1);
    line-height: var(--font-size-figure-line-height);
    white-space: nowrap;
  }

  .value[data-size="display"] > .figure {
    word-spacing: calc(var(--space-8) * -1);
    font-size: var(--font-size-display-font-size);
    font-weight: var(--font-size-display-font-weight);
    line-height: var(--font-size-display-line-height);
  }

  .value[data-size="title"] > .figure {
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .value[data-size="panel-title"] > .figure {
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }

  .value[data-tight] > .figure {
    white-space: normal;
  }

  .value[data-tight] > .figure > span {
    display: inline-block;
    white-space: nowrap;
  }

  /* The unit says what the figure is, and never stands out as it does. */
  .unit {
    font-size: var(--font-size-text-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .value[data-size="display"] .unit {
    font-size: var(--font-size-panel-title-font-size);
  }

  .value[data-size="panel-title"] .unit {
    font-size: var(--font-size-label-font-size);
  }

  @media (pointer: coarse) {
    .value {
      min-inline-size: var(--row-comfortable);
      min-block-size: var(--row-comfortable);
    }
  }

  .words {
    font-weight: var(--font-size-text-font-weight);
  }
</style>
