<!--
  The scene of the gallery (`scene.ts`): the cards of a dashboard in the grid of a dashboard, 24
  columns on a computer, 12 on a tablet and one under 640 px (LAY-1.5).
-->
<script lang="ts">
  import { Panel } from "../src/engines/types/kpi";
  import type { ScenePanel } from "./scene";

  /** The properties of the scene. */
  interface Properties {
    /** Its panels. */
    panels: readonly ScenePanel[];
    /** The person's formats. */
    formats: string;
    /** What leaves the state that was chosen. */
    onDone: () => void;
  }

  const { panels, formats, onDone }: Properties = $props();

  const acts = $derived({
    onRetry: onDone,
    onCancel: onDone,
    onRemoveFilter: onDone,
    onChoose: onDone,
    onUpdate: onDone,
  });
</script>

<div class="scene" data-section="scene">
  {#each panels as { id, title, state, options, isLarge } (id)}
    <div class="place" data-large={isLarge ? "" : undefined}>
      <Panel {state} {title} {options} {formats} {acts} />
    </div>
  {/each}
</div>

<style>
  .scene {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-auto-rows: calc(var(--space-48) * 5 - var(--space-4));
    gap: var(--space-16);
  }

  .place {
    min-inline-size: 0;
  }

  .place[data-large] {
    grid-column: span 2;
    grid-row: span 2;
  }

  .place:nth-last-child(-n + 2) {
    grid-column: span 2;
  }

  @media (max-width: 1023px) {
    .scene {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 639px) {
    .scene {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-12);
    }

    .place[data-large],
    .place:nth-last-child(-n + 2) {
      grid-column: auto;
    }
  }
</style>
