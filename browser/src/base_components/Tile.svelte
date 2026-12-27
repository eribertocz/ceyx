<!--
  The square of the kind of an item, or of what a screen talks about (DSG-12.4, NAV-21.16):
  `selection` behind and `action` on it, a folder in `skeleton` and `text-muted`, a state in its
  colors. It is decoration: what it shows is also a text (NAV-18.3).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";

  /** The properties of a tile. */
  interface Properties {
    /** Its icon. */
    icon: IconName;
    /** What it is drawn as: an item, a folder, or a state. */
    tone?: "item" | "folder" | "positive" | "warning" | "negative";
    /** Whether it is the one of a row, or the large one of a card alone. */
    size?: "row" | "large";
    /** Whether it is a square, or round for the state of the whole (NAV-21.12). */
    shape?: "square" | "round";
    /** Whether the item is new or changed: it has the light of the hero while its row is lit (NAV-21.17). */
    news?: boolean;
  }

  const {
    icon,
    tone = "item",
    size = "row",
    shape = "square",
    news = false,
  }: Properties = $props();
</script>

<span class="ceyx-tile" data-tone={tone} data-size={size} data-shape={shape} aria-hidden="true">
  <Icon name={icon} size={size === "large" ? 24 : 20} />
  {#if news}
    <span class="ceyx-lit"><Icon name={icon} size={size === "large" ? 24 : 20} /></span>
  {/if}
</span>
