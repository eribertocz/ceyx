<!--
  Segmented control (DSG-10.3): one of 2 to 5 short options, all applied at once. A `radiogroup`
  of `radio`, named by the label of the group. The arrow keys move and choose; Home and End
  choose the first and the last. The chosen option has `selection` behind it and a check mark
  (DSG-6.3). A list of another length does not build (`SegmentedOptions`). A label is never cut
  and never breaks into two lines: when the options do not fit side by side in the width there
  is, each at the target of DSG-5.4, the control is drawn as a Select with the same options, label
  and value, whose choice and keys follow the Select (DSG-10.6). The width they need is that of a
  copy of the options, never seen, each with its check mark.
-->
<script lang="ts" generics="Value extends string">
  import { SegmentGroup } from "@ark-ui/svelte";

  import { Icon } from "../icons";
  import {
    edgeOfKey,
    edgeOption,
    fitsSideBySide,
    type SegmentedOptions,
  } from "./catalog/segmented";
  import Select from "./Select.svelte";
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

  $effect(() => {
    const measured = copy;
    const hidden = measured?.parentElement ?? undefined;
    const room = hidden === undefined ? undefined : boxAbove(hidden);
    if (measured === undefined || room === undefined || typeof ResizeObserver === "undefined") {
      return undefined;
    }
    const check = (): void => {
      fits = fitsSideBySide(measured.getBoundingClientRect().width, contentWidth(room));
    };
    let frame = 0;
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(check);
    });
    observer.observe(measured);
    observer.observe(room);
    check();
    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  });

  /** The option of `chosen`, when it is one of the options. */
  function optionOf(chosen: string | null): Segment | undefined {
    return options.find((option) => option.value === chosen);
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
    const group = event.currentTarget;
    if (group instanceof HTMLElement) {
      group.querySelectorAll<HTMLInputElement>("input[type='radio']")[index]?.focus();
    }
  }
</script>

<span class="room" aria-hidden="true">
  <span class="segments copy" bind:this={copy}>
    {#each options as option (option.value)}
      <span class="ceyx-control segment">
        <Icon name="check" />
        <span class="copied" data-text={textIn(catalog, option.text)}></span>
      </span>
    {/each}
  </span>
</span>
{#if !fits}
  <Select
    {label}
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
{/if}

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
    white-space: nowrap;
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
