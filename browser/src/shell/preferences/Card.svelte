<!--
  A card of the Preferences screen (NAV-14.2): a panel, with its `h2` when it has one, and the error notice of a change of the card that failed (NAV-14.4).
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { Notice, catalogInUse, textIn } from "../../base_components";
  import type { TextKey } from "../../texts";

  /** The properties of a card. */
  interface Properties {
    /** The key of the text of its `h2`, and the identifier the index links to. */
    heading?: { readonly text: TextKey; readonly id: string };
    /** The key of the text of its error notice, when a change of the card failed. */
    failure?: TextKey | undefined;
    /** What closes the error notice. */
    onDismiss?: () => void;
    /** What the card holds. */
    children: Snippet;
  }

  const { heading, failure, onDismiss = () => undefined, children }: Properties = $props();

  const catalog = catalogInUse();
</script>

<section class="card ceyx-panel" aria-labelledby={heading?.id}>
  {#if heading !== undefined}
    <h2 class="heading ceyx-heading" id={heading.id} tabindex="-1">
      {textIn(catalog, heading.text)}
    </h2>
  {/if}
  {#if failure !== undefined}
    <Notice tone="negative" message={failure} onClose={onDismiss} />
  {/if}
  {@render children()}
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding: var(--space-24) var(--space-24) var(--space-16);
  }

  .heading {
    scroll-margin-block-start: calc(var(--space-48) * 2);
  }
</style>
