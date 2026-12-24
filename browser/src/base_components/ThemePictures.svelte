<!--
  One of a few looks, each drawn as a small picture of a screen in the themes it shows (NAV-14.2,
  NAV-21.15): a `radiogroup` of native radio buttons, named by its label; the arrow keys move and
  choose. The one chosen has the color of the focus ring as its border and a check mark.
-->
<script lang="ts" generics="Value extends string">
  import type { Theme } from "../design_layer";
  import { Icon, type IconName } from "../icons";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** A look that can be chosen. */
  interface Look {
    /** The value it chooses. */
    readonly value: Value;
    /** Its name. */
    readonly text: Text;
    /** Its icon. */
    readonly icon: IconName;
    /** The themes its picture is drawn in, side by side. */
    readonly themes: readonly Theme[];
  }

  /** The properties of the pictures. */
  interface Properties {
    /** The label of the group, which is its name. */
    label: Text;
    /** The looks, in their order. */
    looks: readonly Look[];
    /** The value chosen. */
    value: Value;
    /** What is done when another one is chosen. */
    onChoose: (value: Value) => void;
  }

  const { label, looks, value, onChoose }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
</script>

<div
  class="ceyx-pictures"
  data-component="radio-group"
  role="radiogroup"
  aria-labelledby={`${id}-label`}
>
  <span class="ceyx-strong" id={`${id}-label`}>{textIn(catalog, label)}</span>
  <div class="looks">
    {#each looks as look (look.value)}
      <label class="look" data-chosen={look.value === value ? "" : undefined}>
        <input
          class="radio"
          type="radio"
          name={id}
          value={look.value}
          checked={look.value === value}
          onchange={() => onChoose(look.value)}
        />
        <span class="picture" data-preview={look.value} aria-hidden="true">
          {#each look.themes as theme (theme)}
            <span class="screen" data-theme={theme}>
              <span class="bar"></span>
              <span class="page">
                <span class="title"></span>
                <span class="card"><span class="mark"></span><span class="mark"></span></span>
                <span class="card"></span>
              </span>
            </span>
          {/each}
          {#if look.value === value}
            <span class="check"><Icon name="check" size={16} /></span>
          {/if}
        </span>
        <span class="text">
          <Icon name={look.icon} size={16} />{textIn(catalog, look.text)}
        </span>
      </label>
    {/each}
  </div>
</div>

<style>
  .ceyx-pictures {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-12);
  }

  .looks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    gap: var(--space-16);
  }

  .look {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    min-inline-size: 0;
    cursor: pointer;
  }

  .radio {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    margin: 0;
    opacity: 0;
  }

  .picture {
    position: relative;
    display: flex;
    box-sizing: border-box;
    block-size: calc(var(--space-32) * 3 + var(--space-8));
    border: var(--stroke-2) solid var(--color-border-control);
    border-radius: var(--radius-panel);
    overflow: hidden;
  }

  .look:hover .picture {
    border-color: var(--color-text-muted);
  }

  .look[data-chosen] .picture {
    border-color: var(--color-focus);
  }

  .radio:focus-visible + .picture {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  .screen {
    display: flex;
    flex: 1;
    min-inline-size: 0;
    background-color: var(--color-surface-sunken);
  }

  .bar {
    flex: none;
    inline-size: 18%;
    background-color: var(--color-bar-surface);
  }

  .page {
    display: grid;
    flex: 1;
    grid-template-columns: 1.4fr 1fr;
    grid-template-rows: auto 1fr;
    gap: var(--space-8);
    min-inline-size: 0;
    padding: var(--space-12) var(--space-8);
  }

  .title {
    grid-column: 1 / -1;
    inline-size: 50%;
    block-size: var(--space-4);
    border-radius: var(--radius-full);
    background-color: var(--color-border-control);
  }

  .card {
    display: flex;
    align-items: flex-end;
    gap: var(--space-4);
    min-inline-size: 0;
    padding: var(--space-8) var(--space-8) 0;
    border-radius: var(--radius-control);
    background-color: var(--color-surface-raised-1);
    overflow: hidden;
  }

  .mark {
    flex: 1;
    max-inline-size: var(--space-12);
    block-size: 55%;
    border-radius: var(--radius-mark) var(--radius-mark) 0 0;
    background-color: var(--color-action);
  }

  .mark + .mark {
    block-size: 90%;
  }

  .check {
    position: absolute;
    inset-block-start: var(--space-8);
    inset-inline-end: var(--space-8);
    display: inline-flex;
    padding: var(--space-2);
    border-radius: var(--radius-full);
    background-color: var(--color-action);
    color: var(--color-text-on-action);
  }

  .text {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  .look[data-chosen] .text {
    color: var(--color-text);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  @media (forced-colors: active) {
    .look[data-chosen] .picture {
      border-color: Highlight;
    }

    .bar {
      border-inline-end: var(--stroke-1) solid CanvasText;
    }

    .card {
      border: var(--stroke-1) solid CanvasText;
    }

    .title {
      forced-color-adjust: none;
      background-color: CanvasText;
    }

    .check {
      forced-color-adjust: none;
      background-color: Highlight;
      color: HighlightText;
    }
  }
</style>
