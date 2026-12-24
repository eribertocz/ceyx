<!--
  The light that follows a choice (REL-6.1): a soft light at the height of the row that has the
  surface, behind the card of the choices or in the hero beside it. It goes with the surface from
  row to row and fades with it (UXQ-5.1). It is decoration: hidden from assistive technology, never
  in the way of the pointer, and absent under high contrast and forced colors. What holds it says
  where it ends.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { putAtHeight, type LitRow } from "./movement";
  import { whenResized } from "./resized";

  /** The properties of the light. */
  interface Properties {
    /** The row it stands at; none while no row has the surface. */
    at: LitRow | undefined;
    /** Whether it is behind the card or in the hero. */
    place: "card" | "hero";
  }

  const { at, place }: Properties = $props();

  let light: HTMLElement | null = $state(null);
  let isLit = false;
  /** Where the list starts in what holds the light, in CSS px: read as the light comes. */
  let start = 0;

  /** Stands at the height of `at`: at once when it comes or the window changes, else on its way. */
  function follow(isStill: boolean): void {
    const holder = light?.offsetParent ?? undefined;
    if (light === null || at === undefined || holder === undefined) {
      return;
    }
    if (isStill) {
      start = at.list.getBoundingClientRect().top - holder.getBoundingClientRect().top;
    }
    putAtHeight(light, start + at.middle, isStill);
  }

  $effect.pre(() => {
    const isNow = at !== undefined;
    untrack(() => {
      follow(!isLit);
      isLit = isNow;
    });
  });

  onMount(() => {
    const holder = light?.offsetParent ?? undefined;
    return holder === undefined
      ? undefined
      : whenResized([holder], () => {
          follow(true);
        });
  });
</script>

<span
  class="ceyx-light"
  bind:this={light}
  data-place={place}
  data-lit={at === undefined ? undefined : ""}
  aria-hidden="true"
></span>
