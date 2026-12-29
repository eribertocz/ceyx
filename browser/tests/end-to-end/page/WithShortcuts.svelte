<!--
  A screen with shortcuts in the frame of the Shell (NAV-1.5, NAV-10.6), which no screen has yet: its
  "Keyboard shortcuts" is a dialog drawn from the top bar.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { provideCatalog } from "../../../src/base_components";
  import Frame from "../../../src/shell/frame/Frame.svelte";
  import { HOME_ALONE } from "../../../src/shell/frame/items";
  import type { Catalog } from "../../../src/texts";

  /** The properties of the screen. */
  interface Properties {
    /** The catalog of the interface language. */
    catalog: Catalog;
  }

  const { catalog }: Properties = $props();

  provideCatalog(untrack(() => catalog));
</script>

<Frame
  brand={{ kind: "product" }}
  barBrand={{ brand: { kind: "product" }, isOnPlate: false, surface: "deep" }}
  contents={{
    left: HOME_ALONE,
    bottom: HOME_ALONE,
    more: [],
    pinned: undefined,
    current: "home",
    address: "/",
    onRetryPinned: () => undefined,
  }}
  place={[{ name: "screen.home", href: "/" }]}
  person="Mariana Rojas"
  help={undefined}
  development={false}
  connection="current"
  shortcuts={[
    { text: "frame.search", keys: "Ctrl+K" },
    { text: "frame.bar.collapse", keys: "Ctrl+B" },
  ]}
  onSignOut={() => undefined}
>
  <h1>Ceyx</h1>
</Frame>
