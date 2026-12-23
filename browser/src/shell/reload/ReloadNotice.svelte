<!--
  The reload offer (ADM-11.2): the warning Notice `reload.offer` and the Button `reload.action`
  (icon `refresh-cw`), which reloads the page at the same address. Closing the notice closes the
  offer.
-->
<script lang="ts">
  import { Notice } from "../../base_components";
  import type { ReloadOffer } from "./offer.svelte";

  /** The properties of the offer. */
  interface Properties {
    /** The offer it draws. */
    offer: ReloadOffer;
  }

  const { offer }: Properties = $props();
</script>

{#if offer.shown}
  <div class="reload ceyx-arrives" data-component="reload">
    <Notice
      tone="warning"
      message="reload.offer"
      look="floating"
      action={{
        kind: "button",
        text: "reload.action",
        icon: "refresh-cw",
        onPress: () => offer.reload(),
      }}
      onClose={() => offer.close()}
    />
  </div>
{/if}

<style>
  /* Under the top bar, so that it never covers what an act said at the bottom. */
  .reload {
    position: fixed;
    inset-block-start: calc(var(--row-comfortable) + var(--space-32));
    inset-inline: var(--space-16);
    z-index: var(--layer-1);
    display: grid;
    justify-content: center;
  }
</style>
