<!-- Search (NAV-21.4) as a screen of the frame. -->
<script lang="ts">
  import { homeSource } from "../home/source";
  import SearchScreen from "../search/SearchScreen.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

<SearchScreen source={homeSource(context)} text={context.text} />
