<!--
  The one polite live region of a screen (NAV-6.9): what it says, once, out of sight (NAV-6.2,
  ERR-5.6); its notices, which stay until they are dismissed and never take the focus (ERR-5.4);
  and what the last act did (NAV-21.6), which leaves by itself after `delay.notice`, but never while
  the pointer or the focus is in it; a refusal stays until it is dismissed. They float at the
  bottom, in the center, over the content and the bottom bar. It is never an alert. What the screen
  offers to show stands in the same place while no notice does (NAV-21.17), out of the region, which
  says it by itself, once.
-->
<script lang="ts">
  import { NOTICE_DELAY, Notice, Offer, catalogInUse, textIn } from "../../base_components";
  import type { Announcer } from "./announcer.svelte";
  import type { ShownNotice, Words } from "./region";

  /** The properties of the live region. */
  interface Properties {
    /** The announcer of the screen. */
    announcer: Announcer;
  }

  const { announcer }: Properties = $props();

  const catalog = catalogInUse();
  /** A notice takes the place of what is offered while it is shown (NAV-21.17). */
  const offered = $derived(
    announcer.content.act === undefined && announcer.content.notices.length === 0
      ? announcer.offered
      : undefined,
  );
  let isPointed = $state(false);
  let isFocused = $state(false);

  $effect.pre(() => {
    void announcer.content.act;
    isPointed = false;
    isFocused = false;
  });

  /** The words to say, as text. */
  function wordsOf(words: Words): string {
    return words.kind === "heading" ? words.heading : textIn(catalog, words.text);
  }

  $effect(() => {
    const act = announcer.content.act;
    if (act === undefined || act.tone === "negative" || isPointed || isFocused) {
      return undefined;
    }
    const leaving = setTimeout(() => announcer.dismiss(act.identity), NOTICE_DELAY);
    return () => {
      clearTimeout(leaving);
    };
  });
</script>

{#snippet shown(notice: ShownNotice)}
  <Notice
    tone={notice.tone}
    message={notice.message}
    action={notice.action}
    look="floating"
    onClose={() => announcer.dismiss(notice.identity)}
  />
{/snippet}

<div class="live-region floats" aria-live="polite">
  {#if announcer.content.spoken !== undefined}
    {#key announcer.content.spoken.sequence}
      <p class="ceyx-hidden">{wordsOf(announcer.content.spoken.words)}</p>
    {/key}
  {/if}
  {#each announcer.content.notices as notice (notice.identity)}
    <div class="notice ceyx-arrives">{@render shown(notice)}</div>
  {/each}
  {#if announcer.content.act !== undefined}
    {#key announcer.content.act}
      <div
        class="notice ceyx-arrives"
        data-part="act"
        role="presentation"
        onpointerenter={() => (isPointed = true)}
        onpointerleave={() => (isPointed = false)}
        onfocusin={() => (isFocused = true)}
        onfocusout={() => (isFocused = false)}
      >
        {@render shown(announcer.content.act)}
      </div>
    {/key}
  {/if}
</div>
<div class="floats">
  {#if offered !== undefined}
    <div class="notice offered">
      <Offer
        message={offered.message}
        names={offered.names}
        act={offered.act}
        onTake={offered.onTake}
        onClose={offered.onClose}
      />
    </div>
  {/if}
</div>

<style>
  .floats {
    position: fixed;
    inset-inline: var(--space-16);
    inset-block-end: var(--space-24);
    z-index: var(--layer-1);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-8);
    pointer-events: none;
  }

  /* Over the bottom bar of a phone, which floats at the edge. */
  :global([data-place="bottom"]) .floats {
    inset-block-end: calc(var(--space-48) + var(--space-16) * 2 + var(--space-8));
  }

  /* On a phone an offer is as wide as the screen less its margins (NAV-21.17). */
  :global([data-place="bottom"]) .offered {
    inline-size: 100%;
  }

  .notice {
    max-inline-size: min(var(--dialog-width), 100%);
    pointer-events: auto;
  }
</style>
