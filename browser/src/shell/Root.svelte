<!--
  The root of the Shell (NAV-1.1): it composes the screens of 0.2.0. Not signed in, it draws the
  Sign-in screen in place of the frame (NAV-1.8, NAV-13). Signed in, it draws the frame around the
  screen the address names, as the router reads it (NAV-1.7, NAV-16.1): Home, Preferences (NAV-14)
  once the person's record can be read, or the notice screen "Not found" (NAV-1.3), also when what
  the address names is not found. The screens of 0.3.0 enter with their rows; until then their
  addresses draw nothing in `main`. Over it, the session warning of the session part, when it is given (SGN-4.7), and the
  reload offer, when an answer carried another version (ADM-11.2). The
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
  import { NotFound } from "./notices";
  import Preferences from "./preferences/Preferences.svelte";
  import type { RootProperties } from "./properties";
  import { ReloadNotice } from "./reload";
  import { WarningDialog } from "./session";
  import { SignIn } from "./signin";

  const properties: RootProperties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const screen = $derived(
    properties.shown?.kind === "not-found"
      ? "not-found"
      : screenOf(properties.path, properties.query),
  );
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
    {:else if screen === "not-found"}
      <NotFound />
    {/if}
  </Frame>
{/if}
{#if properties.session !== undefined}
  <WarningDialog session={properties.session} />
{/if}
{#if properties.reload !== undefined}
  <ReloadNotice offer={properties.reload} />
{/if}
