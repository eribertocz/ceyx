<!--
  The Administration screen at `/admin/<area>` (NAV-15.1 to NAV-15.6, NAV-15.8): the frame of the
  areas around the open area. It keeps in its memory, while it is open, the names of the people it
  read and the person whose activity is shown (NAV-15.6), so it stays drawn when the area changes.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { Following } from "../../base_components";
  import ActivityArea from "../activity/ActivityArea.svelte";
  import FoldersArea from "../folders/FoldersArea.svelte";
  import HealthArea from "../health/HealthArea.svelte";
  import LibraryArea from "../library/LibraryArea.svelte";
  import PeopleArea from "../people/PeopleArea.svelte";
  import type { Area } from "./areas";
  import AreasFrame from "./AreasFrame.svelte";
  import { AdministrationMemory } from "./memory.svelte";
  import type { AdministrationPorts } from "./ports";

  /** The properties of the Administration screen. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: AdministrationPorts;
    /** The area open, one the person may see. */
    area: Area;
  }

  const properties: Properties = $props();

  /** The area drawn: the tabs answer a press first (UXQ-1.3). */
  const drawn = new Following(() => properties.area);
  const memory = new AdministrationMemory(untrack(() => properties.ports.calls));
</script>

<AreasFrame ports={properties.ports} area={properties.area} drawn={drawn.current}>
  {#if drawn.current === "folders"}
    <FoldersArea ports={properties.ports} known={memory.people} />
  {:else if drawn.current === "people"}
    <PeopleArea ports={properties.ports} {memory} />
  {:else if drawn.current === "library"}
    <LibraryArea ports={properties.ports} />
  {:else if drawn.current === "activity"}
    <ActivityArea ports={properties.ports} {memory} />
  {:else}
    <HealthArea ports={properties.ports} />
  {/if}
</AreasFrame>
