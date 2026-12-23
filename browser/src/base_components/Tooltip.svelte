<!--
  Tooltip (DSG-10.3, DSG-6.1): a short text that names or explains, never anything to act on.
  It shows once its trigger has held the pointer or the focus for `delay.rest`; Escape
  hides it without moving the pointer, and closes nothing else (NAV-10.2); it can itself be
  pointed at without closing, and stays until dismissed or until its trigger has neither the
  pointer nor the focus (`tooltip.ts`). It does not show while what its trigger opened is open, so that Escape
  closes that at once. It is joined to its trigger by `aria-describedby`, or is
  the name of an icon button, which then names itself with the same text.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { tooltipPlace, type TooltipSide } from "./catalog/tooltip-place";
  import { catalogInUse, shownIn, type Shown } from "./texts";
  import { REST_DELAY } from "./timing";
  import {
    HIDDEN_TOOLTIP,
    isShown,
    nextPresence,
    startsRest,
    type TooltipEvent,
    type TooltipPresence,
  } from "./tooltip";

  /** How the tooltip is joined to its trigger. */
  type Joining = "describes" | "names";

  /** The properties of a tooltip. */
  interface Properties {
    /** Its text, or the name of what its trigger leads to, such as a pinned item (NAV-16.4). */
    text: Shown;
    /** The element it belongs to, given the identifier of the tooltip when it describes it. */
    trigger: Snippet<[describedBy: string | undefined]>;
    /** Whether it describes its trigger, or is its name. */
    joining?: Joining;
    /** The side of its trigger it stands at. */
    side?: TooltipSide;
  }

  const { text, trigger, joining = "describes", side = "start" }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let presence: TooltipPresence = $state(HIDDEN_TOOLTIP);
  let rest: ReturnType<typeof setTimeout> | undefined;
  const shown = $derived(isShown(presence));
  let holder: HTMLElement | undefined = $state();
  let tip: HTMLElement | undefined = $state();
  let place = $state({ left: 0, top: 0 });

  /** Puts the tooltip beside its trigger, whatever scrolls or cuts what is around it. */
  function stand(): void {
    if (holder !== undefined && tip !== undefined) {
      place = tooltipPlace(
        holder.getBoundingClientRect(),
        { width: tip.offsetWidth, height: tip.offsetHeight },
        { width: innerWidth, height: innerHeight },
        side,
      );
    }
  }

  $effect(() => {
    if (!shown) {
      return undefined;
    }
    stand();
    addEventListener("scroll", stand, { passive: true, capture: true });
    addEventListener("resize", stand);
    addEventListener("keydown", onKeyDown, { capture: true });
    return () => {
      removeEventListener("keydown", onKeyDown, { capture: true });
      removeEventListener("resize", stand);
      removeEventListener("scroll", stand, { capture: true });
    };
  });

  /** Whether the trigger opened something, such as its menu, which says more than its name. */
  function isOpened(): boolean {
    return holder?.querySelector('[aria-expanded="true"]') instanceof Element;
  }

  function on(event: TooltipEvent): void {
    if (event === "rest" && isOpened()) {
      return;
    }
    if (startsRest(presence, event)) {
      clearTimeout(rest);
      rest = setTimeout(() => on("rest"), REST_DELAY);
    }
    presence = nextPresence(presence, event);
    if (presence.holder === "none") {
      clearTimeout(rest);
    }
  }

  $effect(() => () => clearTimeout(rest));

  /** Escape dismisses a shown tooltip, and only it, wherever the focus is. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      on("escape");
    }
  }
</script>

<span
  class="tooltip-holder"
  data-component="tooltip"
  role="presentation"
  bind:this={holder}
  onpointerenter={() => on("enter")}
  onpointerleave={() => on("leave")}
  onfocusin={() => on("focus")}
  onfocusout={() => on("blur")}
  onclick={() => on("press")}
>
  {@render trigger(joining === "describes" ? id : undefined)}
  <span
    class="ceyx-layer ceyx-grows tooltip"
    role="tooltip"
    {id}
    hidden={!shown}
    data-corner={side}
    style:left={`${String(place.left)}px`}
    style:top={`${String(place.top)}px`}
    bind:this={tip}
  >
    {shownIn(catalog, text)}
  </span>
</span>

<style>
  .tooltip-holder {
    position: relative;
    display: inline-flex;
  }

  .tooltip {
    position: fixed;
    inline-size: max-content;
    max-inline-size: var(--frame-bar-expanded);
    padding-block: var(--space-4);
    padding-inline: var(--space-8);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
    font-weight: var(--font-size-label-font-weight);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
    white-space: normal;
  }

  .tooltip[hidden] {
    display: none;
  }
</style>
