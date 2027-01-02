<!--
  What a panel says in the place of its figures (DSH-6.11): that there is no data with these filters,
  that a filter waits for its value, or what failed. A state is always an icon and words, and empty is
  never drawn as an error (DSG-6.4). What does not fit a small panel is reached by scrolling it.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { Icon, type IconName } from "../../icons";

  /** The properties of what a panel says. */
  interface Properties {
    /** Its icon. */
    icon: IconName;
    /** Whether something failed. */
    tone?: "quiet" | "negative";
    /** What it says first. */
    title: string;
    /** What it says next. */
    text?: string | undefined;
    /** What stands under its words. */
    children?: Snippet;
  }

  const { icon, tone = "quiet", title, text, children }: Properties = $props();
</script>

<div class="message ceyx-arrives" data-tone={tone}>
  <div class="head">
    <span class="icon"><Icon name={icon} /></span>
    <p class="title">{title}</p>
  </div>
  {#if text !== undefined}<p class="text">{text}</p>{/if}
  {@render children?.()}
</div>

<style>
  .message {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: flex-start;
    justify-content: safe center;
    gap: var(--space-8);
    min-block-size: 0;
    padding: var(--space-16);
    overflow: hidden auto;
    font-size: var(--font-size-table-value-font-size);
    line-height: var(--font-size-table-value-line-height);
  }

  .head {
    display: flex;
    flex-direction: column;
    gap: inherit;
  }

  .icon {
    display: inline-flex;
    color: var(--color-text-muted);
  }

  .message[data-tone="negative"] .icon {
    color: var(--color-negative);
  }

  .title,
  .text {
    margin: 0;
    overflow-wrap: anywhere;
    text-wrap: pretty;
  }

  .title {
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .text {
    color: var(--color-text-muted);
  }

  :global([data-size-class="very_small"]) .message {
    gap: var(--space-4);
    padding: var(--space-8);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  :global([data-size-class="very_small"]) .head {
    flex-direction: row;
  }

  /* There is room for what happened and for its Button, which says what to do. */
  :global([data-size-class="very_small"]) .text {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
