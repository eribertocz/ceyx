<!--
  Segmented control (DSG-10.3): one of 2 to 5 short options, all applied at once. A `radiogroup`
  of `radio`, named by the label of the group. The arrow keys move and choose; Home and End
  choose the first and the last. The chosen option has `selection` behind it and a check mark
  (DSG-6.3). A list of another length does not build (`SegmentedOptions`).
-->
<script lang="ts" generics="Value extends string">
  import { SegmentGroup } from "@ark-ui/svelte";

  import { Icon } from "../icons";
  import type { SegmentedOptions } from "./catalog/segmented";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An option of the control. */
  interface Segment {
    /** The value it chooses. */
    readonly value: Value;
    /** Its text, short. */
    readonly text: Text;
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
  }

  const { label, options, value, onChoose }: Properties = $props();

  const catalog = catalogInUse();

  /** The option of `chosen`, when it is one of the options. */
  function optionOf(chosen: string | null): Segment | undefined {
    return options.find((option) => option.value === chosen);
  }

  /** Home and End choose the first and the last option that can be chosen. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key !== "Home" && event.key !== "End") {
      return;
    }
    const enabled = options.filter((option) => option.disabled !== true);
    const target = event.key === "Home" ? enabled[0] : enabled[enabled.length - 1];
    if (target === undefined) {
      return;
    }
    event.preventDefault();
    onChoose(target.value);
    const group = event.currentTarget;
    if (group instanceof HTMLElement) {
      const index = options.indexOf(target);
      group.querySelectorAll<HTMLInputElement>("input[type='radio']")[index]?.focus();
    }
  }
</script>

<SegmentGroup.Root
  class="ceyx-segmented"
  data-component="segmented-control"
  {value}
  onkeydown={onKeyDown}
  onValueChange={(details) => {
    const option = optionOf(details.value);
    if (option !== undefined) {
      onChoose(option.value);
    }
  }}
>
  <SegmentGroup.Label class="label">{textIn(catalog, label)}</SegmentGroup.Label>
  <span class="segments">
    {#each options as option (option.value)}
      <SegmentGroup.Item
        class="ceyx-control segment"
        value={option.value}
        disabled={option.disabled ?? false}
      >
        {#if option.value === value}
          <Icon name="check" />
        {/if}
        <SegmentGroup.ItemText>{textIn(catalog, option.text)}</SegmentGroup.ItemText>
        <SegmentGroup.ItemControl />
        <SegmentGroup.ItemHiddenInput />
      </SegmentGroup.Item>
    {/each}
  </span>
</SegmentGroup.Root>

<style>
  :global(.ceyx-segmented) {
    display: inline-flex;
    flex-direction: column;
    gap: var(--space-4);
    border: 0;
    margin: 0;
    padding: 0;
  }

  :global(.ceyx-segmented) :global(.label) {
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .segments {
    display: inline-flex;
    gap: var(--space-2);
  }
</style>
