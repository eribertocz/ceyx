<!--
  A part of a screen drawn some paints after the rest (PRF-3.26), so that a large screen is drawn in
  short tasks: what comes first is seen first. A page that is not laid out draws it at once.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { afterPaint, isLaidOut } from "./after_paint.svelte";

  /** The properties of a part. */
  interface Properties {
    /** The paints it comes after; the next one when not given. */
    after?: number;
    /** What it holds. */
    children: Snippet;
  }

  const { after = 1, children }: Properties = $props();

  /** The paints since the rest was drawn. */
  let paints = $state(isLaidOut() ? 0 : Infinity);

  $effect(() =>
    paints < after
      ? afterPaint(() => {
          paints += 1;
        })
      : undefined,
  );
</script>

{#if paints >= after}{@render children()}{/if}
