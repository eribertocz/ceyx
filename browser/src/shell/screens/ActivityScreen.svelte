<!-- One's own activity (NAV-15.7) as a screen of the frame. -->
<script lang="ts">
  import OwnActivity from "../../administration/areas/OwnActivity.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

{#if context.ports !== undefined}
  <OwnActivity ports={context.ports} />
{/if}
