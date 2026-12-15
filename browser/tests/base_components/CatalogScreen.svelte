<!--
  A screen made for the test of DSG-10.1: drawn with components of the catalog, and, when asked,
  with two interactive elements that no component draws.
-->
<script lang="ts">
  import { Button, IconButton, MenuButton } from "../../src/base_components";

  /** The properties of the screen. */
  interface Properties {
    /** Whether it also draws elements outside the catalog. */
    withStrayElements: boolean;
  }

  const { withStrayElements }: Properties = $props();
</script>

<main>
  <Button text="common.continue" onActivate={() => {}} />
  <IconButton text="common.close" icon="x" onActivate={() => {}} />
  <MenuButton
    text="frame.more"
    acts={[{ value: "help", text: "frame.menu.help" }]}
    onAct={() => {}}
  />
  {#if withStrayElements}
    <input type="text" />
    <div role="button" tabindex="0">stray</div>
  {/if}
</main>
