<!--
  Select (DSG-10.3): one value of a list of 6 or more, or of options too long to sit side by
  side. A `combobox` with a `listbox`, named by its label. Enter, Space or Arrow down open it;
  the arrow keys, Home and End move, a letter jumps, Enter chooses, and Escape closes only the
  list, giving the focus back to the select (NAV-10.2, DSG-5.8).
  Its list is drawn when it is first opened (UXQ-6.3).
-->
<script lang="ts">
  import { Select, createListCollection } from "@ark-ui/svelte";

  import { Icon } from "../icons";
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
  /** The place of the trigger, which stays as it is while a press shrinks the trigger. */
  let place: HTMLElement | null = $state(null);

  const collection = $derived(
    createListCollection({
      items: options.map((option) => ({
        value: option.value,
        label: textIn(catalog, option.text),
        disabled: option.disabled ?? false,
      })),
    }),
  );
</script>

<span class="select" data-component="select">
  <Select.Root
    {collection}
    {disabled}
    lazyMount
    value={[value]}
    positioning={{
      placement: "bottom-start",
      gutter: 4,
      getAnchorElement: () => place,
    }}
    onValueChange={(details) => {
      const [chosen] = details.value;
      if (chosen !== undefined) {
        onChoose(chosen);
      }
    }}
  >
    <Select.Label class={`ceyx-${labelLook}`}>
      {textIn(catalog, label)}
    </Select.Label>
    <Select.Control bind:ref={place}>
      <Select.Trigger class="ceyx-control ceyx-presses trigger">
        <Select.ValueText />
        <Icon name="chevron-down" />
      </Select.Trigger>
    </Select.Control>
    <Select.Positioner style="min-width: var(--reference-width)">
      <Select.Content class="ceyx-layer ceyx-grows list">
        {#each collection.items as item (item.value)}
          <Select.Item class="ceyx-option" {item}>
            <Select.ItemText>{item.label}</Select.ItemText>
            <Select.ItemIndicator><Icon name="check" /></Select.ItemIndicator>
          </Select.Item>
        {/each}
      </Select.Content>
    </Select.Positioner>
  </Select.Root>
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

  .select :global([data-part="root"]) {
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
