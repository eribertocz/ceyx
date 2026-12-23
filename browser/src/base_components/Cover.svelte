<!--
  The cover of a card (DSG-12.7): for a dashboard, one drawing of a dashboard in blocks of
  `selection`, without a figure or a name and the same for every one, so that it never passes for
  the layout of that one; for a folder, its icon. It is decoration.
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";

  /** The bars of the drawing, as parts of 10 of its height. */
  const BARS = [4, 6, 5, 8, 7, 10];

  /** The properties of a cover. */
  interface Properties {
    /** The icon of a folder; none for a dashboard, which has the drawing. */
    icon?: IconName | undefined;
  }

  const { icon }: Properties = $props();
</script>

<span class="cover" data-kind={icon === undefined ? "dashboard" : "folder"} aria-hidden="true">
  {#if icon === undefined}
    <span class="sheet">
      <span class="block"></span>
      <span class="block"></span>
      <span class="block"></span>
      <span class="bars">
        {#each BARS as bar, index (index)}
          <span class="block" style:block-size={`${String(bar * 10)}%`}></span>
        {/each}
      </span>
      <span class="block tall"></span>
    </span>
  {:else}
    <span class="folder"><Icon name={icon} size={24} /></span>
  {/if}
</span>

<style>
  .cover {
    display: grid;
    place-items: center;
    box-sizing: border-box;
    block-size: calc(var(--space-32) * 4);
    overflow: hidden;
    border-start-start-radius: calc(var(--radius-panel) - var(--stroke-1));
    border-start-end-radius: calc(var(--radius-panel) - var(--stroke-1));
    background-color: var(--color-skeleton);
  }

  .cover[data-kind="dashboard"] {
    align-items: end;
    justify-items: start;
    padding-inline: var(--space-24) var(--space-48);
    background-color: var(--color-selection);
  }

  /* A sheet that comes up from the lower edge of the cover. */
  .sheet {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: 1fr 2.6fr;
    gap: var(--space-8);
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(var(--space-48) * 4);
    block-size: calc(var(--space-48) * 2 + var(--space-8));
    padding: var(--space-12) var(--space-12) 0;
    border-radius: var(--radius-control) var(--radius-control) 0 0;
    background-color: var(--color-surface);
    box-shadow: var(--shadow-raised);
  }

  .block {
    border-radius: var(--radius-mark);
    background-color: var(--color-selection);
  }

  .bars {
    display: flex;
    grid-column: span 2;
    align-items: flex-end;
    gap: var(--space-4);
    min-block-size: 0;
  }

  .bars > .block {
    flex: 1;
    border-end-start-radius: 0;
    border-end-end-radius: 0;
  }

  .tall {
    border-end-start-radius: 0;
    border-end-end-radius: 0;
  }

  .folder {
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-48) + var(--space-8));
    block-size: calc(var(--space-48) + var(--space-8));
    border-radius: var(--radius-panel);
    background-color: var(--color-surface);
    color: var(--color-text-muted);
  }

  @media (forced-colors: active) {
    .sheet,
    .block {
      border: var(--stroke-1) solid GrayText;
    }

    .cover,
    .cover[data-kind="dashboard"] {
      border-block-end: var(--stroke-1) solid CanvasText;
      background-color: Canvas;
    }

    .block {
      background-color: Canvas;
    }
  }
</style>
