<!-- Administration (NAV-15) as a screen of the frame: it stays drawn when the open area changes. -->
<script lang="ts">
  import Administration from "../../administration/areas/Administration.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

{#if context.administration !== undefined}
  <Administration {...context.administration} />
{/if}
