<!--
  Search (NAV-21.4) as a screen of the frame. The text is a value of its own, so that a new context
  with the same text never puts it over what is being typed.
-->
<script lang="ts">
  import { homeSource } from "../home/source";
  import SearchScreen from "../search/SearchScreen.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
  const text = $derived(context.text);
</script>

<SearchScreen source={homeSource(context)} {text} />
