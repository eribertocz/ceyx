<!--
  What the frame holds when nobody is signed in: the title of Home, or the notice screen "Not
  found" for an address of no screen; any other screen needs a person (NAV-1.1, NAV-1.3).
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../base_components";
  import type { PathScreen } from "./frame/screens";
  import { NotFound } from "./notices";

  /** The properties of what the frame holds. */
  interface Properties {
    /** The screen the address names. */
    screen: PathScreen;
  }

  const { screen }: Properties = $props();

  const catalog = catalogInUse();
</script>

{#if screen === "home"}
  <h1 class="ceyx-title">{textIn(catalog, "screen.home")}</h1>
{:else if screen === "not-found"}
  <NotFound />
{/if}
