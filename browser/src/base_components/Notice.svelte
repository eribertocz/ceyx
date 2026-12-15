<!--
  Notice (DSG-10.3): something that happened and needs no decision (ERR-5.4). It is drawn inside
  the polite live region of NAV-6.9, with a close button. Positive, warning and negative differ
  by their icon and by their message, which states what happened; a negative notice also shows
  the word of `common.error`. Escape closes it when it has the focus (NAV-10.2).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import IconButton from "./IconButton.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The three kinds of notice. */
  type Tone = "positive" | "warning" | "negative";

  /** The properties of a notice. */
  interface Properties {
    /** Its kind. */
    tone: Tone;
    /** What happened. */
    message: Text;
    /** What is done when it is closed. */
    onClose: () => void;
  }

  const { tone, message, onClose }: Properties = $props();

  const catalog = catalogInUse();

  /** The icon of each kind. */
  const ICONS: Readonly<Record<Tone, IconName>> = {
    positive: "circle-check",
    warning: "triangle-exclamation-point",
    negative: "circle-exclamation-point",
  };

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      onClose();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions: Escape is the notice's own key (DSG-10.3) and its close button is the control -->
<div class="notice" data-component="notice" data-tone={tone} onkeydown={onKeyDown}>
  <span class="tone"><Icon name={ICONS[tone]} /></span>
  <p class="message">
    {#if tone === "negative"}
      <strong class="word">{textIn(catalog, "common.error")}</strong>
    {/if}
    <span>{textIn(catalog, message)}</span>
  </p>
  <IconButton text="common.close" icon="x" onActivate={onClose} />
</div>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    box-sizing: border-box;
    padding-inline: var(--space-12);
    border: var(--stroke-1) solid var(--color-border);
    border-radius: var(--radius-control);
    background-color: var(--color-surface-raised-1);
    color: var(--color-text);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .notice[data-tone="positive"] .tone {
    color: var(--color-positive);
  }

  .notice[data-tone="warning"] .tone {
    color: var(--color-warning);
  }

  .notice[data-tone="negative"] .tone,
  .word {
    color: var(--color-negative);
  }

  .message {
    flex: 1;
    display: flex;
    gap: var(--space-8);
    margin: 0;
  }
</style>
