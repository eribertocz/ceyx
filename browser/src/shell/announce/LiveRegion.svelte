<!--
  The one polite live region of a screen (NAV-6.9): what it says, once, out of sight (NAV-6.2,
  ERR-5.6), and its notices, which stay until they are dismissed and never take the focus
  (ERR-5.4). It is never an alert.
-->
<script lang="ts">
  import { Notice, catalogInUse, textIn } from "../../base_components";
  import type { Announcer } from "./announcer.svelte";
  import type { Words } from "./region";

  /** The properties of the live region. */
  interface Properties {
    /** The announcer of the screen. */
    announcer: Announcer;
  }

  const { announcer }: Properties = $props();

  const catalog = catalogInUse();

  /** The words to say, as text. */
  function wordsOf(words: Words): string {
    return words.kind === "heading" ? words.heading : textIn(catalog, words.text);
  }
</script>

<div class="live-region" aria-live="polite">
  {#if announcer.content.spoken !== undefined}
    {#key announcer.content.spoken.sequence}
      <p class="spoken">{wordsOf(announcer.content.spoken.words)}</p>
    {/key}
  {/if}
  {#each announcer.content.notices as notice (notice.identity)}
    <Notice
      tone={notice.tone}
      message={notice.message}
      action={notice.action}
      onClose={() => announcer.dismiss(notice.identity)}
    />
  {/each}
</div>

<style>
  .live-region {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .spoken {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
