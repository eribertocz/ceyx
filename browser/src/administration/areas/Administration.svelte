<!--
  The Administration screen at `/admin/<area>` (NAV-15.1 to NAV-15.3, NAV-15.5): the frame of the
  areas around the open area. The areas of 0.3.0 drawn here are Folders and Library; People,
  Activity and Health enter with their contracts.
-->
<script lang="ts">
  import LibraryArea from "../library/LibraryArea.svelte";
  import FoldersArea from "../folders/FoldersArea.svelte";
  import type { Area } from "./areas";
  import AreasFrame from "./AreasFrame.svelte";
  import type { AdministrationPorts } from "./ports";

  /** The properties of the Administration screen. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: AdministrationPorts;
    /** The area open, one the person may see. */
    area: Area;
  }

  const properties: Properties = $props();
</script>

<AreasFrame ports={properties.ports} area={properties.area}>
  {#key properties.area}
    {#if properties.area === "folders"}
      <FoldersArea ports={properties.ports} />
    {:else if properties.area === "library"}
      <LibraryArea ports={properties.ports} />
    {/if}
  {/key}
</AreasFrame>
