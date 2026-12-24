<!--
  Segmented control (DSG-10.3): one of 2 to 5 short options, all applied at once. A `radiogroup`
  of native `radio`, named by the label of the group. The arrow keys move and choose; Home and End
  choose the first and the last. The chosen option has `selection` behind it and a check mark
  (DSG-6.3), in the place of the icon it may have; the mark behind it slides from the option
  chosen before (UXQ-5.1). A list of another length does not build (`SegmentedOptions`). A label is never cut
  and never breaks into two lines: when the options do not fit side by side in the width there
  is, each at the target of DSG-5.4, the control is drawn as a Select with the same options, label
  and value, whose choice and keys follow the Select (DSG-10.6). The width they need is that of a
  copy of the options, never seen, each with its check mark.
-->
<script lang="ts" generics="Value extends string">
  import { tick, untrack } from "svelte";

  import { Icon, type IconName } from "../icons";
  import {
    edgeOfKey,
    edgeOption,
    fitsSideBySide,
    type SegmentedOptions,
  } from "./catalog/segmented";
  import Select from "./Select.svelte";
  import { slideOnceDrawn, type Place } from "./movement";
  import { whenResized } from "./resized";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An option of the control. */
  interface Segment {
    /** The value it chooses. */
    readonly value: Value;
    /** Its text, short. */
    readonly text: Text;
    /** Its own icon, in whose place the check mark stands while it is chosen. */
    readonly icon?: IconName;
    /** Whether it cannot be chosen now. */
    readonly disabled?: boolean;
  }

  /** The properties of a segmented control. */
  interface Properties {
    /** The label of the group, which is its name. */
    label: Text;
    /** The 2 to 5 options, in their order. */
    options: SegmentedOptions<Segment>;
    /** The value chosen. */
    value: Value;
    /** What is done when another value is chosen. */
    onChoose: (value: Value) => void;
    /** How its label is drawn: over it, read and not seen, or as the name of its row. */
    labelLook?: "label" | "hidden" | "strong";
  }

  const { label, options, value, onChoose, labelLook = "label" }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  /** The option whose radio has the focus of the keyboard, which draws its ring (DSG-5.5). */
  let ringed: Value | undefined = $state();
  let copy: HTMLElement | undefined = $state();
  let fits = $state(true);

  /** The nearest element above `element` that draws a box: the one whose width there is. */
  function boxAbove(element: HTMLElement): HTMLElement | undefined {
    let above = element.parentElement ?? undefined;
    while (above !== undefined && getComputedStyle(above).display === "contents") {
      above = above.parentElement ?? undefined;
    }
    return above;
  }

  /** The width inside the paddings of `element`, in CSS px. */
  function contentWidth(element: HTMLElement): number {
    const style = getComputedStyle(element);
    const paddings =
      Number.parseFloat(style.paddingInlineStart) + Number.parseFloat(style.paddingInlineEnd);
    return element.clientWidth - (Number.isFinite(paddings) ? paddings : 0);
  }

  /**
   * Follows whether `measured`, the copy, fits in the room there is. It is measured in the frame that
   * draws it, once the page is laid out for it, so that drawing a screen never lays it out twice.
   */
  function followRoom(measured: HTMLElement): () => void {
    let stop = (): void => undefined;
    let frame = requestAnimationFrame(() => {
      const hidden = measured.parentElement;
      const room = hidden === null ? undefined : boxAbove(hidden);
      if (room === undefined) {
        return;
      }
      const check = (): void => {
        fits = fitsSideBySide(measured.getBoundingClientRect().width, contentWidth(room));
      };
      check();
      stop = whenResized([measured, room], () => {
        cancelAnimationFrame(frame);
        frame = requestAnimationFrame(check);
      });
    });
    return () => {
      cancelAnimationFrame(frame);
      stop();
    };
  }

  $effect(() => (copy === undefined ? undefined : followRoom(copy)));

  /** The option chosen: what is around it may change a hundred times while it stays the same. */
  const chosen = $derived(value);
  let group: HTMLElement | undefined = $state();
  let old: Place | undefined;
  /** Where the mark was when an option was pressed, before what the press changes. */
  let pressed: Place | undefined;

  /** The mark of the option chosen. */
  function markIn(segments: HTMLElement | undefined): HTMLElement | undefined {
    return segments?.querySelector<HTMLElement>(".chosen") ?? undefined;
  }

  /** Where the mark is now. */
  function placeOfMark(): Place | undefined {
    return markIn(group)?.getBoundingClientRect();
  }

  $effect.pre(() => {
    void chosen;
    old = pressed ?? untrack(placeOfMark);
    pressed = undefined;
  });

  $effect(() => {
    void chosen;
    const mark = untrack(() => markIn(group));
    if (mark !== undefined && old !== undefined) {
      slideOnceDrawn(mark, old);
    }
  });

  /** The option of `chosen`, when it is one of the options. */
  function optionOf(chosen: string | null): Segment | undefined {
    return options.find((option) => option.value === chosen);
  }

  /**
   * The option `chosen` was pressed: its radio has the focus in every browser. The mark is measured
   * before what it changes, which may be the look of the whole page (PRF-3.26).
   */
  async function choose(radio: HTMLInputElement, chosen: Value): Promise<void> {
    radio.focus();
    pressed = placeOfMark();
    onChoose(chosen);
    await tick();
    pressed = undefined;
  }

  /** A press of the label of the group gives the focus to the option chosen. */
  function focusChosen(): void {
    group?.querySelector<HTMLInputElement>("input:checked")?.focus();
  }

  /** Home and End choose the first and the last option that can be chosen. */
  function onKeyDown(event: KeyboardEvent): void {
    const edge = edgeOfKey(event.key);
    const index = edge === undefined ? undefined : edgeOption(options, edge);
    const target = index === undefined ? undefined : options[index];
    if (index === undefined || target === undefined) {
      return;
    }
    event.preventDefault();
    onChoose(target.value);
    group?.querySelectorAll<HTMLInputElement>("input[type='radio']")[index]?.focus();
  }
</script>

<span class="room" aria-hidden="true">
  <span class="ceyx-segments copy" bind:this={copy}>
    {#each options as option (option.value)}
      <span class="ceyx-control ceyx-segment">
        <Icon name="check" />
        <span class="copied" data-text={textIn(catalog, option.text)}></span>
      </span>
    {/each}
  </span>
</span>
{#if !fits}
  <Select
    {label}
    {labelLook}
    {options}
    {value}
    onChoose={(chosen) => {
      const option = optionOf(chosen);
      if (option !== undefined) {
        onChoose(option.value);
      }
    }}
  />
{:else}
  <div
    class="ceyx-segmented"
    data-component="segmented-control"
    data-part="root"
    role="radiogroup"
    aria-labelledby={`${id}-label`}
  >
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions: the label only leads the pointer to the radios, which the keyboard reaches by themselves -->
    <span class={`ceyx-${labelLook}`} id={`${id}-label`} data-part="label" onclick={focusChosen}>
      {textIn(catalog, label)}
    </span>
    <span class="ceyx-segments" bind:this={group}>
      {#each options as option, index (option.value)}
        {@const isChosen = option.value === value}
        <label
          class="ceyx-control ceyx-segment"
          data-part="item"
          data-state={isChosen ? "checked" : "unchecked"}
          data-disabled={option.disabled === true ? "" : undefined}
          data-focus-visible={option.value === ringed ? "" : undefined}
        >
          {#if isChosen}
            <span class="chosen"></span>
            <Icon name="check" />
          {:else if option.icon !== undefined}
            <Icon name={option.icon} />
          {/if}
          <span id={`${id}-text-${String(index)}`} data-part="item-text">
            {textIn(catalog, option.text)}
          </span>
          <span class="end" aria-hidden="true"></span>
          <input
            class="ceyx-hidden"
            type="radio"
            name={id}
            value={option.value}
            checked={isChosen}
            disabled={option.disabled ?? false}
            aria-labelledby={`${id}-text-${String(index)}`}
            onchange={(event) => {
              void choose(event.currentTarget, option.value);
            }}
            onfocus={(event) => {
              ringed = event.currentTarget.matches(":focus-visible") ? option.value : undefined;
            }}
            onblur={() => {
              ringed = undefined;
            }}
            onkeydown={onKeyDown}
          />
        </label>
      {/each}
    </span>
  </div>
{/if}

<style>
  .ceyx-segmented {
    position: relative;
    display: inline-flex;
    flex-direction: column;
    gap: var(--space-4);
    border: 0;
    margin: 0;
    padding: 0;
  }

  .ceyx-segments {
    display: inline-flex;
    gap: var(--space-2);
    box-sizing: border-box;
    isolation: isolate;
    padding: var(--space-2);
    border: var(--stroke-1) solid var(--color-border);
    border-radius: calc(var(--radius-control) + var(--space-2));
    background-color: var(--color-surface-sunken);
    white-space: nowrap;
  }

  .ceyx-segments :global(.ceyx-segment) {
    position: relative;
    block-size: calc(var(--row) - var(--space-4) - var(--stroke-2));
    border-color: transparent;
    background-color: transparent;
    color: var(--color-text-muted);
    font-weight: var(--font-size-label-font-weight);
  }

  .ceyx-segments :global(.ceyx-segment:hover:not([data-disabled])) {
    background-color: transparent;
    color: var(--color-text);
  }

  .ceyx-segments :global(.ceyx-segment[data-state="checked"]) {
    background-color: transparent;
    color: var(--color-text);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .chosen {
    position: absolute;
    inset: calc(var(--stroke-1) * -1);
    z-index: -1;
    transform-origin: top left;
    border-radius: var(--radius-control);
    background-color: var(--color-selection);
  }

  :global([data-theme^="high-contrast"]) .ceyx-segments {
    border-color: var(--color-border-control);
  }

  /* What is pressed is as high as the whole control (DSG-5.4). */
  .ceyx-segments :global(.ceyx-segment)::before {
    content: "";
    position: absolute;
    inset-block: calc((var(--space-2) + var(--stroke-1) * 2) * -1);
    inset-inline: 0;
    z-index: -1;
  }

  @media (pointer: coarse) {
    .ceyx-segments :global(.ceyx-segment) {
      block-size: calc(var(--row-comfortable) - var(--space-4) - var(--stroke-2));
      min-block-size: 0;
    }
  }

  @media (forced-colors: active) {
    .chosen {
      display: none;
    }
  }

  .room {
    position: absolute;
    inline-size: 0;
    block-size: 0;
    overflow: hidden;
    visibility: hidden;
    pointer-events: none;
  }

  .copy {
    inline-size: max-content;
  }

  /* The text of a copied option is drawn, never written, so that it is found only once. */
  .copied::after {
    content: attr(data-text);
  }
</style>
