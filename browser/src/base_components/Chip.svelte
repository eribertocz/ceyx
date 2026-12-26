<!--
  Chip (DSG-12.5): a word of state, an icon and its word on its state surface, with round ends; or
  a word with no state, such as a role (NAV-21.11), on `skeleton`; or what another person did to an
  item (NAV-21.17); or a tag, with the Button that
  takes it away.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { Icon, type IconName } from "../icons";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** The properties of a chip. */
  interface Properties {
    /** Its word. */
    text: Shown;
    /** The icon of its state; none for a word without a state. */
    icon?: IconName | undefined;
    /** Its state. */
    tone?: "none" | "positive" | "warning" | "negative" | "news" | "tag";
    /** What takes the word away, such as a tag of an entry. */
    children?: Snippet;
  }

  const { text, icon, tone = "none", children }: Properties = $props();

  const catalog = catalogInUse();
</script>

<span class="ceyx-chip" data-tone={tone} data-icon={icon}>
  {#if icon !== undefined}<Icon name={icon} size={16} />{/if}
  <span>{shownIn(catalog, text)}</span>
  {@render children?.()}
</span>
