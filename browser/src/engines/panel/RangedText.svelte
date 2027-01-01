<!--
  A text with ranges of dates in it: none breaks inside, in any language, unless it alone is wider than
  the room there is.
-->
<script lang="ts">
  import { piecesOf } from "./pieces";

  /** The properties of the text. */
  interface Properties {
    /** The text. */
    text: string;
    /** The ranges it has, as they are written in it, in their order. */
    ranges?: readonly string[] | undefined;
  }

  const { text, ranges = [] }: Properties = $props();
</script>

{#each piecesOf(text, ranges) as piece, index (index)}{#if piece.isWhole}<span class="whole">
      {piece.text}
    </span>{:else}{piece.text}{/if}{/each}

<style>
  .whole {
    display: inline-block;
  }
</style>
