<!--
  Tooltip (DSG-10.3, DSG-6.1): a short text that names or explains, never anything to act on.
  It shows after `delay.rest` with the pointer on its trigger and at once on the focus; Escape
  hides it without moving the pointer, and closes nothing else (NAV-10.2); it can itself be
  pointed at without closing, and stays until dismissed or until its trigger has neither the
  pointer nor the focus (`tooltip.ts`). It is joined to its trigger by `aria-describedby`, or is
  the name of an icon button, which then names itself with the same text.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { catalogInUse, textIn, type Text } from "./texts";
  import { REST_DELAY } from "./timing";
  import {
    HIDDEN_TOOLTIP,
    isShown,
    nextPresence,
    type TooltipEvent,
    type TooltipPresence,
  } from "./tooltip";

  /** How the tooltip is joined to its trigger. */
  type Joining = "describes" | "names";

  /** The properties of a tooltip. */
  interface Properties {
    /** Its text. */
    text: Text;
    /** The element it belongs to, given the identifier of the tooltip when it describes it. */
    trigger: Snippet<[describedBy: string | undefined]>;
    /** Whether it describes its trigger, or is its name. */
    joining?: Joining;
  }

  const { text, trigger, joining = "describes" }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let presence: TooltipPresence = $state(HIDDEN_TOOLTIP);
  let rest: ReturnType<typeof setTimeout> | undefined;
  const shown = $derived(isShown(presence));

  function on(event: TooltipEvent): void {
    presence = nextPresence(presence, event);
  }

  function enter(): void {
    on("enter");
    clearTimeout(rest);
    rest = setTimeout(() => on("rest"), REST_DELAY);
  }

  function leave(): void {
    clearTimeout(rest);
    on("leave");
  }

  $effect(() => () => clearTimeout(rest));

  /** Escape dismisses a shown tooltip, and only it, wherever the focus is. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape" && shown) {
      event.stopPropagation();
      on("escape");
    }
  }
</script>

<svelte:window onkeydowncapture={onKeyDown} />

<span
  class="tooltip-holder"
  data-component="tooltip"
  role="presentation"
  onpointerenter={enter}
  onpointerleave={leave}
  onfocusin={() => on("focus")}
  onfocusout={() => on("blur")}
>
  {@render trigger(joining === "describes" ? id : undefined)}
  <span class="ceyx-layer tooltip" role="tooltip" {id} hidden={!shown}>
    {textIn(catalog, text)}
  </span>
</span>

<style>
  .tooltip-holder {
    position: relative;
    display: inline-flex;
  }

  .tooltip {
    position: absolute;
    inset-block-start: 100%;
    inset-inline-start: 0;
    padding-block: var(--space-4);
    padding-inline: var(--space-8);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
    white-space: nowrap;
  }

  .tooltip[hidden] {
    display: none;
  }
</style>
