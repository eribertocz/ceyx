<!--
  Notice (DSG-10.3): something that happened and needs no decision (ERR-5.4). It is drawn inside
  the polite live region of NAV-6.9, with a close button. Positive, warning and negative differ
  by their icon and by their message, which states what happened; a negative notice also shows
  the word of `common.error`. It may carry one action after its message: a Button, such as "Undo"
  (NAV-19.8), or a Link, such as "Show it" (NAV-20.3). Escape closes it when it has the focus
  (NAV-10.2).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import Button from "./Button.svelte";
  import IconButton from "./IconButton.svelte";
  import Link from "./Link.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The three kinds of notice. */
  type Tone = "positive" | "warning" | "negative";

  /** The one action of a notice: a Button that acts, or a Link to a place. */
  type Action =
    | {
        readonly kind: "button";
        readonly text: Text;
        readonly icon?: IconName;
        readonly onPress: () => void;
      }
    | { readonly kind: "link"; readonly text: Text; readonly href: string };

  /** The properties of a notice. */
  interface Properties {
    /** Its kind. */
    tone: Tone;
    /** What happened. */
    message: Text;
    /** What is done when it is closed. */
    onClose: () => void;
    /** Its one action, if any. */
    action?: Action | undefined;
    /** Whether it stands among the parts of a screen, or floats over them (NAV-21.6). */
    look?: "placed" | "floating";
  }

  const { tone, message, onClose, action, look = "placed" }: Properties = $props();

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
<div
  class="notice ceyx-layer"
  data-look={look}
  data-component="notice"
  data-tone={tone}
  onkeydown={onKeyDown}
>
  <span class="tone"><Icon name={ICONS[tone]} /></span>
  <p class="message">
    {#if tone === "negative"}
      <strong class="word">{textIn(catalog, "common.error")}</strong>
    {/if}
    <span>{textIn(catalog, message)}</span>
  </p>
  {#if action?.kind === "button"}
    <Button
      text={action.text}
      emphasis="quiet"
      {...action.icon === undefined ? {} : { icon: action.icon }}
      onActivate={action.onPress}
    />
  {:else if action?.kind === "link"}
    <Link text={action.text} href={action.href} />
  {/if}
  <IconButton text="common.close" icon="x" emphasis="quiet" tooltip="end" onActivate={onClose} />
</div>

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    min-block-size: calc(var(--row-comfortable) + var(--space-12));
    padding-block: var(--space-4);
    padding-inline: var(--space-16) var(--space-8);
  }

  .notice[data-look="placed"] {
    box-shadow: var(--shadow-panel);
  }

  .tone {
    display: inline-flex;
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
    flex-wrap: wrap;
    column-gap: var(--space-8);
    margin: 0;
    padding-block: var(--space-8);
    overflow-wrap: anywhere;
  }
</style>
