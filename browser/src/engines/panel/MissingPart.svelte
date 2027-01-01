<!--
  What a panel shows in the place of a part that did not answer (KPI-1.18, DSH-6.11): which part it
  is, why, and "Retry". The other parts are whole, and stay as they are.
-->
<script lang="ts">
  import { IconButton, catalogInUse, textIn } from "../../base_components";
  import type { PanelFailure } from "../../chart_format";
  import type { TextKey } from "../../texts";
  import { Icon } from "../../icons";
  import { saidOf } from "./failure";

  /** The properties of a missing part. */
  interface Properties {
    /** The text of the part. */
    part: TextKey;
    /** Why it is missing. */
    failure: PanelFailure;
    /** Asks for it again. */
    onRetry: () => void;
  }

  const { part, failure, onRetry }: Properties = $props();

  const catalog = catalogInUse();
  const title = $derived(
    textIn(catalog, { key: "panel.partial", arguments: { part: textIn(catalog, part) } }),
  );
</script>

<div class="missing">
  <span class="icon"><Icon name="circle-exclamation-point" size={16} /></span>
  <p class="words">
    <strong>{title}</strong>
    <span class="why">{textIn(catalog, saidOf(failure).title)}</span>
  </p>
  <IconButton
    text="common.retry"
    icon="refresh-cw"
    emphasis="quiet"
    tooltip="end"
    onActivate={onRetry}
  />
</div>

<style>
  .missing {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .icon {
    display: inline-flex;
    color: var(--color-negative);
  }

  .words {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 0 var(--space-8);
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .words > strong {
    font-weight: var(--font-size-panel-title-font-weight);
  }

  /* The icon and "Retry" say it where there is no room for words, which are still read. */
  :global([data-size-class="very_small"]) .words {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    overflow: hidden;
    clip-path: inset(50%);
  }

  .why {
    color: var(--color-text-muted);
  }

  /* No color of a state is read on a deep surface (KPI-2.2): the icon and the words say it. */
  :global([data-surface="deep"]) .missing,
  :global([data-surface="deep"]) :is(.icon, .why) {
    color: var(--color-hero-text);
  }
</style>
