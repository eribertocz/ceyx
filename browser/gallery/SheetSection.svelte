<!--
  A part of the sheet of a type (UXQ-3.1): its panels, each in its box and under its name. A box wider
  than the window is reached by scrolling its own place.
-->
<script lang="ts">
  import { Panel } from "../src/engines/types/kpi";
  import type { KpiSheetPanel } from "../src/engines/types/kpi/sheet";
  import type { SheetSection } from "../src/engines/sheet";

  /** The properties of the part. */
  interface Properties {
    /** What it holds. */
    section: SheetSection<KpiSheetPanel>;
    /** The person's formats. */
    formats: string;
    /** Hears each act of a panel, by its name. */
    onAct: (act: string) => void;
  }

  const { section, formats, onAct }: Properties = $props();

  const acts = $derived({
    onRetry: () => onAct("retry"),
    onCancel: () => onAct("cancel"),
    onRemoveFilter: (id: string) => onAct(`remove ${id}`),
    onChoose: (id: string) => onAct(`choose ${id}`),
    onUpdate: () => onAct("update"),
  });
</script>

<section class="part" aria-labelledby={`section-${section.name}`} data-section={section.name}>
  <h2 class="ceyx-heading" id={`section-${section.name}`}>{section.name}</h2>
  <div class="panels">
    {#each section.panels as { name, box, properties } (name)}
      <figure class="place" data-panel={name}>
        <figcaption class="ceyx-label">{name}</figcaption>
        <div
          class="box"
          style:inline-size={`${String(box.width)}px`}
          style:block-size={`${String(box.height)}px`}
        >
          <Panel {...properties} {formats} {acts} onAct={(act) => onAct(act)} />
        </div>
      </figure>
    {/each}
  </div>
</section>

<style>
  .part {
    display: grid;
    gap: var(--space-16);
  }

  .panels {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-24);
  }

  .place {
    display: grid;
    gap: var(--space-8);
    max-inline-size: 100%;
    margin: 0;
    overflow-x: auto;
    padding: var(--space-4);
  }

  .place > figcaption {
    color: var(--color-text-muted);
  }
</style>
