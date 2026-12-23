<!--
  An item of the left bar (NAV-2.1, NAV-16.2): a Link with its icon and its text; contracted, its
  icon alone, its text being its name and its tooltip (DSG-8.2).
-->
<script lang="ts">
  import { Link, Tooltip, type Shown } from "../../base_components";
  import type { IconName } from "../../icons";

  /** The properties of an item of the bar. */
  interface Properties {
    /** Its text. */
    text: Shown;
    /** The address of its screen. */
    href: string;
    /** Its icon. */
    icon: IconName;
    /** Whether its screen is the one shown. */
    current: boolean;
    /** Whether the bar is contracted. */
    isCollapsed: boolean;
  }

  const { text, href, icon, current, isCollapsed }: Properties = $props();
</script>

{#snippet link()}
  <Link {text} {href} {icon} {current} place="bar" collapsed={isCollapsed} />
{/snippet}

{#if isCollapsed}
  <Tooltip {text} joining="names" side="beside">
    {#snippet trigger()}{@render link()}{/snippet}
  </Tooltip>
{:else}
  {@render link()}
{/if}
