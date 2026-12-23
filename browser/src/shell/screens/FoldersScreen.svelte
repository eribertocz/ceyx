<!-- Folders (NAV-18) as a screen of the frame, with the folder the address read open. -->
<script lang="ts">
  import FolderView from "../../administration/folders/FolderView.svelte";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();
</script>

{#if context.ports !== undefined}
  <FolderView
    ports={context.ports}
    folder={context.folder}
    placed={context.entry}
    visit={context.visit}
  />
{/if}
