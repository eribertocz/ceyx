<!--
  A drawing of dashboards, without a figure (NAV-21.14): two sheets, one over the other, with blocks
  and bars. It is decoration, for the hero of Sign-in, and high contrast and forced colors have
  none.
-->
<script lang="ts">
  /** The bars of the second sheet, as parts of 10 of its height. */
  const BARS = [3, 5, 4, 6, 8, 10];
</script>

<div class="drawing" aria-hidden="true" data-part="drawing">
  <div class="sheet first">
    <span class="block strong"></span>
    <span class="block ceyx-drawn"></span>
    <span class="block ceyx-drawn"></span>
    <span class="block wide ceyx-drawn"></span>
    <span class="block ceyx-drawn"></span>
  </div>
  <div class="sheet second">
    {#each BARS as bar, index (index)}
      <span
        class="block bar"
        class:ceyx-drawn={index !== BARS.length - 1}
        class:strong={index === BARS.length - 1}
        style:block-size={`${String(bar * 10)}%`}
      ></span>
    {/each}
  </div>
</div>

<style>
  .drawing {
    position: relative;
    inline-size: 100%;
    max-inline-size: calc(var(--space-48) * 10);
    block-size: calc(var(--space-48) * 5 + var(--space-24));
  }

  .sheet {
    position: absolute;
    display: grid;
    gap: var(--space-8);
    box-sizing: border-box;
    padding: var(--space-16);
    border-radius: var(--radius-panel);
    background-color: var(--color-surface);
    box-shadow: var(--shadow-over);
  }

  .first {
    inset-block: 0 var(--space-48);
    inset-inline: 0 30%;
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: 1fr 2.4fr;
  }

  .second {
    inset-block: 38% 0;
    inset-inline: 48% 0;
    grid-template-columns: repeat(6, 1fr);
    align-items: end;
  }

  .block {
    border-radius: var(--radius-mark);
  }

  .wide {
    grid-column: span 2;
  }

  .strong {
    background-color: var(--color-action);
  }

  :global([data-theme^="high-contrast"]) .drawing {
    display: none;
  }

  @media (forced-colors: active) {
    .drawing {
      display: none;
    }
  }
</style>
