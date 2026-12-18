<!--
  The background of the Sign-in screen (NAV-13.5): `surface-dimmed` with two soft glows of
  `color.chart.ceyx.1` and `color.chart.ceyx.2`, a dot grid of `border` and two lines like a chart
  along the bottom. It is decorative, so a screen reader never reads it, and it is not drawn under
  high contrast or forced colors, where the screen is `surface` alone.
-->
<div class="backdrop" aria-hidden="true" data-part="backdrop">
  <div class="glow first"></div>
  <div class="glow second"></div>
  <div class="dots"></div>
  <svg class="lines" viewBox="0 0 1440 200" preserveAspectRatio="none" focusable="false">
    <path
      class="area"
      d="M0 112 C 180 96 300 102 460 76 S 700 26 860 40 S 1040 60 1200 28 S 1380 0 1440 4 L 1440 200 L 0 200 Z"
    />
    <path
      class="line solid"
      d="M0 112 C 180 96 300 102 460 76 S 700 26 860 40 S 1040 60 1200 28 S 1380 0 1440 4"
    />
    <path
      class="line dashed"
      d="M0 150 C 200 142 360 146 520 120 S 760 90 940 100 S 1180 110 1300 80 S 1420 70 1440 70"
    />
  </svg>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }

  .glow {
    position: absolute;
    inline-size: 70%;
    block-size: 60%;
    opacity: 0.12;
  }

  .first {
    inset-block-start: -20%;
    inset-inline-start: -20%;
    background-image: radial-gradient(closest-side, var(--color-chart-ceyx-1), transparent);
  }

  .second {
    inset-block-end: -20%;
    inset-inline-end: -20%;
    background-image: radial-gradient(closest-side, var(--color-chart-ceyx-2), transparent);
  }

  .dots {
    position: absolute;
    inset: 0;
    background-image: radial-gradient(
      circle,
      var(--color-border) var(--stroke-1),
      transparent var(--stroke-1)
    );
    background-size: var(--space-24) var(--space-24);
  }

  .lines {
    position: absolute;
    inset-inline: 0;
    inset-block-end: 0;
    inline-size: 100%;
    block-size: 16%;
  }

  .line {
    vector-effect: non-scaling-stroke;
    stroke-width: var(--stroke-1-5);
  }

  .area {
    fill: var(--color-chart-ceyx-1);
    fill-opacity: 0.08;
  }

  .solid {
    fill: none;
    stroke: var(--color-chart-ceyx-1);
  }

  .dashed {
    fill: none;
    stroke: var(--color-chart-ceyx-2);
    stroke-dasharray: var(--space-8) var(--space-8);
  }

  :global([data-theme^="high-contrast"]) .backdrop {
    display: none;
  }

  @media (forced-colors: active) {
    .backdrop {
      display: none;
    }
  }
</style>
