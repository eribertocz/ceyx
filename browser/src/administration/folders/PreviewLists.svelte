<!--
  See before doing (NAV-19.7, NAV-21.7): the three lists of what an act would change, each an `h3`
  with its count and only when it has rows: who gains access, who loses it and who changes level; a
  row is the group, the name of the folder or entry and its levels. With changes not listed, the
  line `preview.omitted`; with no change, `preview.none`. While the answer is waited for, its place
  is kept by a skeleton of the same height, whatever comes, so that the dialog does not move when it
  arrives (UXQ-1.2); a longer answer scrolls inside, by the keyboard too.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import type { ShownPreview } from "./preview";

  /** The properties of the lists of a preview. */
  interface Properties {
    /** What the dialog shows of the preview; none while it is waited for. */
    preview: ShownPreview | undefined;
  }

  const { preview }: Properties = $props();

  const catalog = catalogInUse();
  let lists: HTMLElement | undefined = $state();
  let isLong = $state(false);

  $effect(() => {
    void preview;
    isLong = lists instanceof HTMLElement && lists.scrollHeight > lists.clientHeight;
  });
</script>

{#if preview === undefined}
  <div class="preview ceyx-inset" aria-busy="true">
    <span class="ceyx-skeleton long"></span>
    <span class="ceyx-skeleton short"></span>
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex: what scrolls is reached by the keyboard (WCAG 2.1.1) -->
  <div class="preview ceyx-inset ceyx-arrives" tabindex={isLong ? 0 : undefined} bind:this={lists}>
    {#each preview.lists as list (list.kind)}
      <section class="list">
        <h3 class="ceyx-heading">{textIn(catalog, list.heading)}</h3>
        <ul class="rows">
          {#each list.rows as row, index (index)}
            <li class="row">
              <span class="ceyx-text">{row.group}</span>
              <span class="ceyx-second">{row.name}</span>
              <span class="ceyx-second">{textIn(catalog, row.levels)}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
    {#if preview.omitted !== undefined}
      <p class="ceyx-muted">{textIn(catalog, preview.omitted)}</p>
    {/if}
    {#if preview.none}
      <p class="ceyx-muted">{textIn(catalog, "preview.none")}</p>
    {/if}
  </div>
{/if}

<style>
  .preview {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-12);
    block-size: calc(var(--space-48) * 4);
    padding: var(--space-16);
    overflow-y: auto;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .rows {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: baseline;
    gap: var(--space-8);
    padding-block: var(--space-4);
  }

  .long,
  .short {
    block-size: var(--space-12);
    margin-block: var(--space-4);
  }

  .long {
    inline-size: 60%;
  }

  .short {
    inline-size: 40%;
  }
</style>
