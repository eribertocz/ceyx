<!-- The mark of Ceyx (`reference/ceyx-mark.svg`), with the text alternative it needs, if any. -->
<script lang="ts">
  /** The properties of the mark. */
  interface Properties {
    /** Its text alternative; empty when a text beside it says the name. */
    name?: string;
  }

  const { name = "" }: Properties = $props();

  /** The address of the mark. */
  const MARK = new URL("./ceyx-mark.svg", import.meta.url).href;
</script>

<img class="mark" src={MARK} alt={name} data-part="mark" />

<style>
  .mark {
    display: block;
    flex: none;
    inline-size: calc(var(--space-32) + var(--space-4));
    block-size: calc(var(--space-32) + var(--space-4));
  }
</style>
