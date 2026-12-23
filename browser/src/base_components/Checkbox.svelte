<!--
  Checkbox (DSG-10.3): one of several independent yes-or-no choices kept on saving, or one in a
  form. A native `checkbox`, named by its label; Space turns it. Its states: hover
  (`surface-sunken` behind it), focus (the ring of DSG-5.5), selected (`selection` behind its box
  and a check mark), disabled (`text-muted`, `aria-disabled`, no focus, no act), and, in a tree,
  mixed (`aria-checked="mixed"`, a bar in its box).
-->
<script lang="ts">
  import { Icon } from "../icons";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** Whether a checkbox is chosen: yes, no, or, in a tree, some of its children. */
  type Checked = boolean | "mixed";

  /** The properties of a checkbox. */
  interface Properties {
    /** Its label, which is its name. */
    label: Shown;
    /** More about it, on a second line, which describes it. */
    detail?: string | undefined;
    /** Whether it is chosen. */
    checked: Checked;
    /** What is done when a person turns it, with its new value. */
    onChange: (checked: boolean) => void;
    /** Whether it cannot be used now. */
    disabled?: boolean;
  }

  const { label, detail, checked, onChange, disabled = false }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
</script>

<label
  class="ceyx-choice"
  data-component="checkbox"
  data-checked={checked === true ? "" : undefined}
  data-disabled={disabled ? "" : undefined}
>
  <span class="box">
    <input
      type="checkbox"
      aria-label={detail === undefined ? undefined : shownIn(catalog, label)}
      aria-describedby={detail === undefined ? undefined : `${id}-detail`}
      checked={checked === true}
      indeterminate={checked === "mixed"}
      {disabled}
      aria-disabled={disabled ? "true" : undefined}
      onchange={(event) => {
        if (!disabled) {
          onChange(event.currentTarget.checked);
        }
      }}
    />
    {#if checked === true}
      <Icon name="check" size={16} />
    {:else if checked === "mixed"}
      <span class="bar"></span>
    {/if}
  </span>
  <span class="ceyx-stack">
    <span>{shownIn(catalog, label)}</span>
    {#if detail !== undefined}
      <span class="ceyx-second" id={`${id}-detail`}>{detail}</span>
    {/if}
  </span>
</label>

<style>
  .ceyx-choice {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    box-sizing: border-box;
    min-block-size: var(--row);
    padding-inline: var(--space-4);
    border-radius: var(--radius-control);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
    cursor: pointer;
  }

  .ceyx-choice:hover:not([data-disabled]) {
    background-color: var(--color-surface-sunken);
  }

  .ceyx-choice[data-disabled] {
    color: var(--color-text-muted);
    cursor: default;
  }

  .box {
    position: relative;
    display: inline-grid;
    place-items: center;
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
  }

  .box > :global(*) {
    grid-area: 1 / 1;
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: 100%;
    margin: 0;
    border: var(--stroke-1) solid var(--color-border-control);
    border-radius: var(--radius-mark);
    background-color: var(--color-surface);
    appearance: none;
    cursor: inherit;
  }

  input:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  input:checked,
  input:indeterminate {
    background-color: var(--color-selection);
  }

  .box > :global(.icon),
  .bar {
    pointer-events: none;
  }

  .bar {
    inline-size: var(--space-8);
    block-size: var(--stroke-2);
    background-color: currentColor;
  }

  :global([data-theme^="high-contrast"]) input:checked,
  :global([data-theme^="high-contrast"]) input:indeterminate {
    border: var(--stroke-2) solid var(--color-action);
  }

  @media (pointer: coarse) {
    .ceyx-choice {
      min-block-size: var(--row-comfortable);
    }
  }

  @media (forced-colors: active) {
    input {
      border-color: ButtonText;
      background-color: Canvas;
    }

    input:checked,
    input:indeterminate {
      border: var(--stroke-2) solid Highlight;
      background-color: Canvas;
    }

    .ceyx-choice[data-disabled] {
      color: GrayText;
    }

    /* The mark of mixed keeps the color of the text, which forced colors would take away. */
    .bar {
      forced-color-adjust: none;
    }
  }
</style>
