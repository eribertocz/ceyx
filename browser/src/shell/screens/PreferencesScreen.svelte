<!-- Preferences (NAV-14) as a screen of the frame, once the person's record can be read. -->
<script lang="ts">
  import Preferences from "../preferences/Preferences.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

{#if context.preferences !== undefined}
  <Preferences source={context.preferences} announcer={context.signedIn.announcer} />
{/if}
