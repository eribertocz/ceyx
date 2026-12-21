<!--
  Radio group (DSG-10.3): one of 2 to 5 options with a sentence each, in a form saved as a whole.
  A `radiogroup` of native `radio`, named by the label of the group; the arrow keys move and
  choose. Each option is named by its text and described by its sentence. Its states: hover
  (`surface-sunken` behind it), focus (the ring of DSG-5.5), selected (`selection` behind its
  mark and a check mark), disabled (`text-muted`, `aria-disabled`, no focus, no act). A list of
  another length does not build (`SegmentedOptions`).
-->
<script lang="ts" generics="Value extends string">
  import { Icon } from "../icons";
  import type { SegmentedOptions } from "./catalog/segmented";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An option of the group. */
  interface RadioOption {
    /** The value it chooses. */
    readonly value: Value;
    /** Its text, which is its name. */
    readonly text: Text;
    /** The sentence that says what it means. */
    readonly sentence: Text;
    /** Whether it cannot be chosen now. */
    readonly disabled?: boolean;
  }

  /** The properties of a radio group. */
  interface Properties {
    /** The label of the group, which is its name. */
    label: Text;
    /** The 2 to 5 options, in their order. */
    options: SegmentedOptions<RadioOption>;
    /** The value chosen; none before one is. */
    value: Value | undefined;
    /** What is done when another value is chosen. */
    onChoose: (value: Value) => void;
  }

  const { label, options, value, onChoose }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
</script>

<div
  class="ceyx-radio-group"
  data-component="radio-group"
  role="radiogroup"
  aria-labelledby={`${id}-label`}
>
  <span class="label" id={`${id}-label`}>{textIn(catalog, label)}</span>
  {#each options as option, index (option.value)}
    <label
      class="option"
      data-checked={option.value === value ? "" : undefined}
      data-disabled={option.disabled === true ? "" : undefined}
    >
      <span class="mark">
        <input
          type="radio"
          name={id}
          value={option.value}
          checked={option.value === value}
          disabled={option.disabled ?? false}
          aria-disabled={option.disabled === true ? "true" : undefined}
          aria-labelledby={`${id}-text-${index}`}
          aria-describedby={`${id}-sentence-${index}`}
          onchange={() => {
            onChoose(option.value);
          }}
        />
        {#if option.value === value}
          <Icon name="check" size={16} />
        {/if}
      </span>
      <span class="words">
        <span id={`${id}-text-${index}`}>{textIn(catalog, option.text)}</span>
        <span class="sentence" id={`${id}-sentence-${index}`}>
          {textIn(catalog, option.sentence)}
        </span>
      </span>
    </label>
  {/each}
</div>

<style>
  .ceyx-radio-group {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .label {
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .option {
    display: flex;
    align-items: flex-start;
    gap: var(--space-8);
    box-sizing: border-box;
    min-block-size: var(--row);
    padding: var(--space-8);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .option:hover:not([data-disabled]) {
    background-color: var(--color-surface-sunken);
  }

  .option[data-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  .mark {
    display: inline-grid;
    place-items: center;
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
  }

  .mark > :global(*) {
    grid-area: 1 / 1;
  }

  .mark > :global(.icon) {
    pointer-events: none;
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: 100%;
    margin: 0;
    border: var(--stroke-1) solid var(--color-border-control);
    border-radius: var(--radius-full);
    background-color: var(--color-surface);
    appearance: none;
    cursor: inherit;
  }

  input:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  input:checked {
    background-color: var(--color-selection);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .sentence {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  :global([data-theme^="high-contrast"]) input:checked {
    border: var(--stroke-2) solid var(--color-action);
  }

  @media (pointer: coarse) {
    .option {
      min-block-size: var(--row-comfortable);
    }
  }

  @media (forced-colors: active) {
    input {
      border-color: ButtonText;
      background-color: Canvas;
    }

    input:checked {
      border: var(--stroke-2) solid Highlight;
      background-color: Canvas;
    }

    .option[data-disabled],
    .option[data-disabled] .sentence {
      color: GrayText;
    }
  }
</style>
