<!--
  The chip beside the name of an item another person added or changed (NAV-21.17), which stays until
  the folder is opened again.
-->
<script lang="ts">
  import { Chip } from "../../base_components";
  import { CHANGE_TEXTS, type ItemChange } from "./changes";

  /** The properties of the chip. */
  interface Properties {
    /** What happened to the item; nothing is drawn when nothing did. */
    change: ItemChange | undefined;
  }

  const { change }: Properties = $props();
</script>

{#if change !== undefined}<Chip text={CHANGE_TEXTS[change]} tone="news" />{/if}
