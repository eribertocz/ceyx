<!--
  The root of the Shell (NAV-1.1): it composes the screens of 0.2.0. Signed in, it draws the frame
  around the screen the path names (NAV-1.7): Home here; Preferences and the notice screens are
  drawn by their own parts of the Shell, which take their places in `main`. Over it, the
  session warning of the session part, when it is given (SGN-4.7). The catalog is the one
  it is first given: a change of language draws the root again.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { provideCatalog } from "../base_components";
  import { brandOf } from "./frame/brand";
  import { connectionOf } from "./frame/connection";
  import Frame from "./frame/Frame.svelte";
  import { screenOf } from "./frame/screens";
  import Home from "./Home.svelte";
  import type { RootProperties } from "./properties";
  import { WarningDialog } from "./session";

  const properties: RootProperties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const screen = $derived(screenOf(properties.path));
</script>

<Frame
  brand={brandOf(properties.installation, properties.theme)}
  help={properties.installation.help}
  development={properties.installation.development}
  connection={connectionOf(properties.protocol)}
  onSignOut={properties.onSignOut}
>
  {#if screen === "home"}
    <Home />
  {/if}
</Frame>
{#if properties.session !== undefined}
  <WarningDialog session={properties.session} />
{/if}
