<!--
  The root of the Shell (NAV-1.1): it composes the screens of 0.2.0. Not signed in, it draws the
  Sign-in screen in place of the frame (NAV-1.8, NAV-13). Signed in, it draws the frame around the
  screen the path names (NAV-1.7): Home, or Preferences (NAV-14) once the person's record can be
  read; the notice screens are drawn by their own parts of the Shell, which take their places in
  `main`. Over it, the session warning of the session part, when it is given (SGN-4.7). The
  catalog is the one it is first given; a catalog that follows the language redraws each text in
  place, without a reload (DSG-9.2).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { provideCatalog } from "../base_components";
  import { brandOf } from "./frame/brand";
  import { connectionOf } from "./frame/connection";
  import Frame from "./frame/Frame.svelte";
  import { screenOf } from "./frame/screens";
  import Home from "./Home.svelte";
  import Preferences from "./preferences/Preferences.svelte";
  import type { RootProperties } from "./properties";
  import { WarningDialog } from "./session";
  import { SignIn } from "./signin";

  const properties: RootProperties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const screen = $derived(screenOf(properties.path));
</script>

{#if properties.signIn !== undefined}
  <SignIn
    installation={properties.installation}
    theme={properties.theme}
    values={properties.signIn}
  />
{:else}
  <Frame
    brand={brandOf(properties.installation, properties.theme)}
    help={properties.installation.help}
    development={properties.installation.development}
    connection={connectionOf(properties.protocol)}
    onSignOut={properties.onSignOut}
  >
    {#if screen === "home"}
      <Home />
    {:else if screen === "preferences" && properties.preferences !== undefined}
      <Preferences source={properties.preferences} />
    {/if}
  </Frame>
{/if}
{#if properties.session !== undefined}
  <WarningDialog session={properties.session} />
{/if}
