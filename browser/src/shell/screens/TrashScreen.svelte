<!-- The Trash bin (NAV-20) as a screen of the frame. -->
<script lang="ts">
  import TrashView from "../../administration/folders/TrashView.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

{#if context.ports !== undefined}
  <TrashView ports={context.ports} />
{/if}
