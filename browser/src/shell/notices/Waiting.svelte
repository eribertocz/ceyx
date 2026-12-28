<!--
  The logo that says "wait" (IDY-3), in the middle of the window while Ceyx opens for the first time
  and while it leaves for the sign-in page, and nowhere else (IDY-3.2). It takes no press: what
  arrives is under it at once, and it leaves over it (IDY-3.3). The mark is decoration; its text is
  said once, politely, as the region that says it is in the page before it (IDY-3.4).
-->
<script module lang="ts">
  import { mount, unmount } from "svelte";

  import type { Catalog } from "../../texts";
  import type { ShownWait, Waited } from "./waiting";
  import Waiting from "./Waiting.svelte";

  /** Puts the logo that says "wait" for `waited` in `target`, its text in the words of `catalog`. */
  export function showWait(target: HTMLElement, waited: Waited, catalog: Catalog): ShownWait {
    const waiting = mount(Waiting, { target, props: { waited, catalog } });
    let isGone = false;
    const remove = (): void => {
      if (!isGone) {
        isGone = true;
        void unmount(waiting);
      }
    };
    return {
      leave: () => {
        waiting.fade(remove);
      },
      remove,
    };
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";

  import { afterPaint, textIn } from "../../base_components";
  import { play } from "../../base_components/movement";
  import { EASING_EXIT, OPEN_DURATION } from "../../base_components/timing";

  /** The properties of the logo that says "wait". */
  interface Properties {
    /** What is waited for. */
    waited: Waited;
    /** The catalog of its text. */
    catalog: Catalog;
  }

  const { waited, catalog }: Properties = $props();

  let layer: HTMLElement | undefined = $state();
  let isSaid = $state(false);
  const text = $derived(textIn(catalog, waited === "opening" ? "start.wait" : "signin.leaving"));

  onMount(() => afterPaint(() => (isSaid = true)));

  /** The logo leaves with a fade, and `gone` is told when it ends. */
  export function fade(gone: () => void): void {
    const leaving =
      layer === undefined
        ? undefined
        : play(layer, {
            from: { opacity: 1 },
            to: { opacity: 0 },
            duration: OPEN_DURATION,
            easing: EASING_EXIT,
            isHeld: true,
          });
    if (leaving === undefined) {
      gone();
      return;
    }
    leaving.addEventListener("finish", gone);
    leaving.addEventListener("cancel", gone);
  }
</script>

<div class="ceyx-waits ceyx-arrives" data-part="wait" bind:this={layer}>
  <!-- Over a screen that stays, its plate is a layer; over the page alone, nothing shows it. -->
  <div class="plate" class:ceyx-layer={waited === "leaving"} aria-hidden="true">
    <span class="ceyx-mark" data-part="mark" data-surface="page" data-size="96" data-file="moving"
    ></span>
  </div>
  <p class="ceyx-hidden" role="status">{isSaid ? text : ""}</p>
</div>
