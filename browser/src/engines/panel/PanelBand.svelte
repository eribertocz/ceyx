<!--
  The line at the top of a panel that says something of all its figures (DSH-6.1, DSH-6.11,
  UXQ-7.4): that they are not current, with the moment of their data, or how long a request has
  waited. It keeps its place whatever the size of the panel, and the figures take the room under it.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { Icon, type IconName } from "../../icons";

  /** The properties of the line. */
  interface Properties {
    /** Its icon. */
    icon: IconName;
    /** Whether it warns. */
    tone?: "quiet" | "warning";
    /** What it says. */
    title: string;
    /** What it says next, where there is room. */
    text?: string | undefined;
    /** What it says under that, in a panel with room for a sentence. */
    detail?: string | undefined;
    /** What is done about it. */
    children?: Snippet;
  }

  const { icon, tone = "quiet", title, text, detail, children }: Properties = $props();
</script>

<div class="band" data-tone={tone}>
  <Icon name={icon} size={16} />
  <div class="words">
    <strong class="title">{title}</strong>
    {#if text !== undefined}<span class="text">{text}</span>{/if}
    {#if detail !== undefined}<span class="detail">{detail}</span>{/if}
  </div>
  {@render children?.()}
</div>

<style>
  .band {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-8);
    padding-block: var(--space-4);
    padding-inline: var(--space-16) var(--space-8);
    background-color: var(--color-surface-dimmed);
    color: var(--color-text-dimmed);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .band[data-tone="warning"] {
    background-color: var(--color-warning-surface);
    color: var(--color-warning);
  }

  /* On a deep surface a line that only waits is of it; one that warns keeps its own (KPI-2.2). */
  :global([data-surface="deep"]) > .band[data-tone="quiet"] {
    background-color: color-mix(in srgb, var(--color-hero-text) 18%, transparent);
    color: var(--color-hero-text);
  }

  .words {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-8);
    min-inline-size: 0;
    min-block-size: var(--space-24);
  }

  .title {
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .band[data-tone="warning"] :is(.text, .detail) {
    background-color: var(--color-warning-surface);
    color: var(--color-text);
  }

  .detail {
    flex-basis: 100%;
    display: none;
  }

  :global(:is([data-size-class="medium"], [data-size-class="large"])) .detail {
    display: block;
  }

  :global([data-size-class="very_small"]) .band {
    padding-inline: var(--space-8) var(--space-4);
  }

  :global([data-size-class="very_small"]) .text {
    display: none;
  }
</style>
