<!--
  An icon of Lucide (DSG-8.1), drawn in the color of the text beside it at one of the sizes
  `icon.16`, `icon.20` and `icon.24`: its SVG file is the mask of a box filled with the current
  color, so that no string is read as markup (ENG-3.12). An icon only repeats or adorns the text
  beside it, so a screen reader never reads it; what it means is always said by a text. The star of
  what is a favorite is drawn full: its shape is filled behind its line (NAV-21.5).
-->
<script lang="ts">
  import { iconAddress, type IconName, type IconSize } from "./names";

  /** The properties of an icon. */
  interface Properties {
    /** The Lucide name of the icon. */
    name: IconName;
    /** Its size in CSS px; 20 in a component (DSG-10.4). */
    size?: IconSize;
    /** Whether the star is drawn full. */
    full?: boolean;
  }

  const { name, size = 20, full = false }: Properties = $props();
</script>

{#if full}
  <span class="whole" data-full={name} data-size={size} aria-hidden="true">
    <span class="body"></span>
    {@render line()}
  </span>
{:else}
  {@render line()}
{/if}

{#snippet line()}
  <span
    class="icon"
    aria-hidden="true"
    data-icon={name}
    data-size={size}
    style:mask-image={`url("${iconAddress(name)}")`}
  ></span>
{/snippet}

<style>
  .icon {
    display: inline-block;
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
    background-color: currentColor;
    mask-repeat: no-repeat;
    mask-position: center;
    mask-size: 100% 100%;
  }

  .icon[data-size="16"] {
    inline-size: var(--icon-16);
    block-size: var(--icon-16);
  }

  .icon[data-size="24"] {
    inline-size: var(--icon-24);
    block-size: var(--icon-24);
  }

  .whole {
    display: inline-grid;
    flex: none;
  }

  .whole > * {
    grid-area: 1 / 1;
  }

  /* The outline of the star, by its corners. */
  .body {
    background-color: currentColor;
    clip-path: polygon(
      50% 9%,
      62% 29%,
      68% 34%,
      91% 38%,
      75% 56%,
      73% 64%,
      76% 87%,
      54% 77%,
      46% 77%,
      24% 87%,
      27% 64%,
      25% 56%,
      9% 38%,
      32% 34%,
      38% 29%
    );
  }

  @media (forced-colors: active) {
    .body,
    .icon {
      forced-color-adjust: none;
    }
  }
</style>
