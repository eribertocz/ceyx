<!--
  The reload offer (ADM-11.2): the warning Notice `reload.offer` and the Button `reload.action`
  (icon `refresh-cw`), which reloads the page at the same address. Closing the notice closes the
  offer.
-->
<script lang="ts">
  import { Button, Notice } from "../../base_components";
  import type { ReloadOffer } from "./offer.svelte";

  /** The properties of the offer. */
  interface Properties {
    /** The offer it draws. */
    offer: ReloadOffer;
  }

  const { offer }: Properties = $props();
</script>

{#if offer.shown}
  <div class="reload" data-component="reload">
    <Notice tone="warning" message="reload.offer" onClose={() => offer.close()} />
    <Button text="reload.action" icon="refresh-cw" onActivate={() => offer.reload()} />
  </div>
{/if}

<style>
  .reload {
    position: fixed;
    inset-block-end: var(--space-16);
    inset-inline: var(--space-16);
    z-index: var(--layer-1);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-8);
  }
</style>
