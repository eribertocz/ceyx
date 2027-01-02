<!--
  The light of a highlighted panel (KPI-2.2): it goes from the top corner of one side to the deep surface,
  and ends before the trend, so that no mark is on it. It is decoration: high contrast and forced colors,
  whose two ends are equal, have none.
-->
<script lang="ts">
  /** The properties of the light. */
  interface Properties {
    /** How far down it goes, as CSS. */
    height: string;
    /** How far it goes from its side, as CSS. */
    width?: string;
    /** The side it comes from: the other one when the trend stands beside the figures. */
    side?: "start" | "end";
  }

  const { height, width = "100%", side = "end" }: Properties = $props();
</script>

<span
  class="light"
  aria-hidden="true"
  data-part="light"
  data-side={side}
  style:block-size={height}
  style:inline-size={width}
></span>

<style>
  .light {
    position: absolute;
    /* To the very edge of the panel, whose border it takes the place of. */
    inset-block-start: calc(var(--stroke-1) * -1);
    inset-inline-end: calc(var(--stroke-1) * -1);
    background-image: radial-gradient(
      100% 100% at 100% 0,
      var(--color-hero-glow),
      40%,
      var(--color-hero-surface)
    );
    pointer-events: none;
  }

  .light[data-side="start"] {
    inset-inline: calc(var(--stroke-1) * -1) auto;
    background-image: radial-gradient(
      100% 100% at 0 0,
      var(--color-hero-glow),
      40%,
      var(--color-hero-surface)
    );
  }

  :global([data-theme^="high-contrast"]) .light {
    display: none;
  }

  @media (forced-colors: active) {
    .light {
      display: none;
    }
  }
</style>
