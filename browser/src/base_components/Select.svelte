<!--
  Select (DSG-10.3): one value of a list of 6 or more, or of options too long to sit side by
  side. A `combobox` with a `listbox`, named by its label. Enter, Space or Arrow down open it;
  the arrow keys, Home and End move, a letter jumps, Enter chooses, and Escape closes only the
  list, giving the focus back to the select (NAV-10.2, DSG-5.8).
  Its list and what moves in it (`SelectList.svelte`) are made when the pointer or the focus reaches
  it, or by the press that opens it, so that a screen with selects is drawn at once (UXQ-6.3); the press
  is answered before the list is there (UXQ-1.3).
-->
<script lang="ts">
  import { tick } from "svelte";

  import { Icon } from "../icons";
  import { afterPaint } from "./after_paint.svelte";
  import type { SelectListComponent, SelectMachine } from "./select";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An option of the select. */
  interface SelectOption {
    /** The value it chooses. */
    readonly value: string;
    /** Its text. */
    readonly text: Text;
    /** Whether it cannot be chosen now. */
    readonly disabled?: boolean;
  }

  /** The properties of a select. */
  interface Properties {
    /** The label of the select, which is its name. */
    label: Text;
    /** The options, in their order. */
    options: readonly SelectOption[];
    /** The value chosen. */
    value: string;
    /** What is done when another value is chosen. */
    onChoose: (value: string) => void;
    /** Whether it cannot be used now. */
    disabled?: boolean;
    /** How its label is drawn: over it, read and not seen, or as the name of its row. */
    labelLook?: "label" | "hidden" | "strong";
  }

  const {
    label,
    options,
    value,
    onChoose,
    disabled = false,
    labelLook = "label",
  }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  /** The place of the trigger, which stays as it is while a press shrinks the trigger. */
  let place: HTMLElement | null = $state(null);
  let trigger: HTMLButtonElement | undefined = $state();
  let List: SelectListComponent | undefined = $state.raw();
  /** What opens the list and moves in it, once it is made. */
  let machine: SelectMachine | undefined = $state.raw();
  let isAsked = false;
  /** What was pressed before the list was there: it is done once it is. */
  let waiting: (() => void) | undefined = $state.raw();

  const items = $derived(
    options.map((option) => ({
      value: option.value,
      label: textIn(catalog, option.text),
      disabled: option.disabled ?? false,
    })),
  );
  const shown = $derived(items.find((item) => item.value === value)?.label);

  /** Makes the list, once, after what is on the screen is painted. */
  function make(): void {
    if (isAsked || disabled) {
      return;
    }
    isAsked = true;
    afterPaint(() => {
      import("./opened").then(
        (chunk) => (List = chunk.SelectList),
        () => {
          // The next press asks for it again.
          isAsked = false;
          waiting = undefined;
        },
      );
    });
  }

  /** Does `press` when the list is there: `event` is then given to what moves in it. */
  function later(event: Event, press: () => void): void {
    event.preventDefault();
    waiting = press;
    make();
  }

  /** A press of the pointer before the list is there. */
  function onClick(event: MouseEvent): void {
    later(event, () => trigger?.click());
  }

  /** A key before the list is there: those that open it, move or jump are done once it is. */
  function onKeyDown(event: KeyboardEvent): void {
    const isMeant = event.key !== "Tab" && event.key !== "Escape" && event.key !== "Shift";
    if (!isMeant || event.ctrlKey || event.metaKey) {
      return;
    }
    const { key, code, altKey } = event;
    const again = { key, code, altKey, bubbles: true, cancelable: true };
    later(event, () => trigger?.dispatchEvent(new KeyboardEvent("keydown", again)));
  }

  /**
   * The list is there: it is told that the trigger has the focus, which came before it and without
   * which it hears no key, and what was pressed meanwhile is done.
   */
  async function onReady(ready: SelectMachine): Promise<void> {
    machine = ready;
    await tick();
    if (document.activeElement === trigger) {
      trigger?.dispatchEvent(new FocusEvent("focusin", { bubbles: true }));
    }
    const press = waiting;
    waiting = undefined;
    if (press !== undefined) {
      afterPaint(press);
    }
  }
</script>

<span class="select" data-component="select">
  <div data-scope="select" data-part="root">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions: the label only leads the pointer to the select, which the keyboard reaches by itself -->
    <span
      class={`ceyx-${labelLook}`}
      id={`${id}-label`}
      data-part="label"
      onclick={() => trigger?.focus()}
    >
      {textIn(catalog, label)}
    </span>
    <div data-scope="select" data-part="control" bind:this={place}>
      <button
        type="button"
        role="combobox"
        aria-haspopup="listbox"
        aria-expanded={waiting !== undefined}
        aria-controls={machine === undefined ? undefined : `${id}-list`}
        aria-labelledby={`${id}-label`}
        data-state="closed"
        data-disabled={disabled ? "" : undefined}
        {disabled}
        onclick={onClick}
        onkeydown={onKeyDown}
        onpointerenter={make}
        onpointerdown={make}
        onfocus={make}
        {...machine?.().getTriggerProps()}
        id={`${id}-trigger`}
        class="ceyx-control ceyx-presses trigger"
        bind:this={trigger}
      >
        <span data-part="value-text">{shown}</span>
        <Icon name="chevron-down" />
      </button>
    </div>
    {#if List !== undefined}
      <List
        {id}
        {place}
        {items}
        {value}
        {disabled}
        {onChoose}
        onReady={(ready) => void onReady(ready)}
      />
    {/if}
  </div>
</span>

<style>
  /* Over the bars and over the headers of the lists that come after it. */
  .select :global([data-part="positioner"]) {
    --z-index: var(--layer-2) !important;
  }

  .select {
    display: inline-flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  /* Its own root alone: the list has another, which takes no room. */
  .select > [data-part="root"] {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .select :global(.trigger) {
    justify-content: space-between;
    inline-size: 100%;
    /* A long value takes the lines it needs, and never leaves its trigger (UXQ-1.5). */
    block-size: auto;
    min-block-size: var(--row);
    padding-block: var(--space-2);
    overflow-wrap: anywhere;
    text-align: start;
  }

  @media (pointer: coarse) {
    .select :global(.trigger) {
      min-block-size: var(--row-comfortable);
    }
  }

  /*
   * The list is as wide as its trigger, and wider when an option and its mark need more, but never
   * than the window, which it does not leave (UXQ-1.5).
   */
  .select :global(.list) {
    flex-direction: column;
    gap: var(--space-2);
    max-block-size: calc(var(--row) * 8);
    overflow-y: auto;
    box-sizing: border-box;
    inline-size: max-content;
    min-inline-size: 100%;
    max-inline-size: calc(100dvw - var(--space-32));
    padding: var(--space-8);
  }

  .select :global(.list:not([hidden])) {
    display: flex;
  }

  .select :global(.list .ceyx-option) {
    flex: none;
  }

  .select :global(.list [data-part="item-text"]) {
    flex: auto;
  }

  .select :global(.list:focus-visible) {
    outline: none;
  }
</style>
