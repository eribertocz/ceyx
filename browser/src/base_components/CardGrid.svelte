<!--
  A grid of Cards (NAV-17.2, NAV-18.3): one column under 640 px; while its items are read, four
  skeletons. A long grid is drawn a few cards after each paint, so that no task is long (PRF-3.26):
  first those of the window, then the ones under it, which wait for a movement to end (UXQ-5.3).
  An item that enters, leaves or changes place moves as UXQ-5.1 says.
-->
<script lang="ts" generics="Item">
  import { untrack, type Snippet } from "svelte";

  import { Arriving, afterMovement, afterPaint, isLaidOut } from "./after_paint.svelte";
  import { ListMovement } from "./movement";
  import type { StandingOut } from "./standing_out";

  /** The skeletons of a grid whose items are being read. */
  const SKELETONS = [0, 1, 2, 3];

  /** The most cards drawn in one task. */
  const CARDS_AT_ONCE = 4;

  /** The properties of a grid of cards. */
  interface Properties {
    /** The items, in their order. */
    items: readonly Item[];
    /** What tells an item from the others. */
    keyOf: (item: Item) => string;
    /** The card of an item. */
    card?: Snippet<[Item]>;
    /** Whether the cards are one column (under 640 px). */
    narrow: boolean;
    /** Whether the items are being read. */
    loading?: boolean;
    /** The items that stand out for a while, if any. */
    standingOut?: StandingOut | undefined;
  }

  const { items, keyOf, card, narrow, loading = false, standingOut }: Properties = $props();

  const movement = new ListMovement();
  /** The items: a change around the grid that leaves them moves nothing. */
  const listed = $derived(items);
  let grid: HTMLElement | null = $state(null);
  let shown = $state(isLaidOut() ? CARDS_AT_ONCE : Infinity);

  /** Whether the cards drawn filled the window once: until then what was awaited is not whole. */
  let isFilled = $state(!isLaidOut());
  const arriving = new Arriving(() => isFilled);

  /** Whether the cards drawn go past the end of the window. */
  function fillsWindow(): boolean {
    return grid !== null && grid.getBoundingClientRect().bottom > innerHeight;
  }

  $effect(() => {
    if (loading) {
      return undefined;
    }
    if (shown >= items.length) {
      isFilled = true;
      return undefined;
    }
    const next = shown + CARDS_AT_ONCE;
    const draw = (): void => {
      shown = next;
    };
    let cancel = afterPaint(() => {
      if (fillsWindow()) {
        isFilled = true;
        cancel = afterMovement(draw);
      } else {
        draw();
      }
    });
    return () => {
      cancel();
    };
  });

  $effect.pre(() => {
    void listed;
    untrack(() => {
      movement.keep(grid);
    });
  });

  $effect(() => {
    void listed;
    untrack(() => {
      movement.move(grid);
    });
  });
</script>

{#if loading}
  <ul class="cards" data-narrow={narrow ? "" : undefined} aria-busy="true">
    {#each SKELETONS as index (index)}
      <li class="waiting"><span class="ceyx-skeleton whole" data-shape="panel"></span></li>
    {/each}
  </ul>
{:else}
  <ul
    class="cards ceyx-arrives"
    data-drawing={isFilled ? undefined : ""}
    data-arriving={arriving.isLayer ? "" : undefined}
    data-narrow={narrow ? "" : undefined}
    bind:this={grid}
  >
    {#each items.slice(0, shown) as item (keyOf(item))}
      <li
        class={standingOut?.holds(keyOf(item)) === true ? "ceyx-tints ceyx-presses" : undefined}
        data-tinted={standingOut?.isTinted === true ? "" : undefined}
        data-key={keyOf(item)}
      >
        {@render card?.(item)}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .cards {
    position: relative;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--frame-bar-expanded), 1fr));
    gap: var(--space-24);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .cards[data-narrow] {
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-16);
  }

  .waiting {
    block-size: calc(var(--space-48) * 4);
  }

  .whole {
    block-size: 100%;
  }
</style>
