<!--
  An icon of Lucide (DSG-8.1), drawn in the color of the text beside it at one of the sizes
  `icon.16`, `icon.20` and `icon.24`: its SVG file is the mask of a box filled with the current
  color, so that no string is read as markup (ENG-3.12). An icon only repeats or adorns the text
  beside it, so a screen reader never reads it; what it means is always said by a text.
-->
<script lang="ts">
  import { iconAddress, type IconName, type IconSize } from "./names";

  /** The properties of an icon. */
  interface Properties {
    /** The Lucide name of the icon. */
    name: IconName;
    /** Its size in CSS px; 20 in a component (DSG-10.4). */
    size?: IconSize;
  }

  const { name, size = 20 }: Properties = $props();
</script>

<span
  class="icon"
  aria-hidden="true"
  data-icon={name}
  data-size={size}
  style:mask-image={`url("${iconAddress(name)}")`}
></span>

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

  @media (forced-colors: active) {
    .icon {
      forced-color-adjust: none;
    }
  }
</style>
