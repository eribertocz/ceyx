<!--
  The Trash bin at `/trash` (NAV-20): the `h1` `screen.trash` and the line `trash.intro`, then the
  sections `trash.folders` and `trash.entries`; with no row in both, the one line `trash.empty`.
  Recovering a row sends `recover` or `recover_folder` at once; done, the row leaves the list and
  the polite live region says `trash.recovered` with the Link `trash.recovered.show`; refused, a
  negative Notice with the text of the code (NAV-20.3). Opening it moves the focus to its `h1`.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
  import { recover } from "./done";
  import { entryItem, folderItem } from "./items";
  import { FolderNames } from "./names.svelte";
  import type { FolderPorts } from "./ports";
  import { TrashLists } from "./trash.svelte";
  import TrashSection from "./TrashSection.svelte";

  /** The properties of the Trash bin. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: FolderPorts;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const lists = new TrashLists(ports.calls);
  const names = new FolderNames(ports.calls);
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  const narrow = $derived(widthOf(viewportWidth) === "narrow");

  $effect(() => {
    const folders = lists.folders.items;
    untrack(() => {
      for (const folder of folders) {
        names.know(folder.id, folder.name);
      }
    });
  });

  onMount(() => {
    heading?.focus();
    void lists.open();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen">
  <h1 class="title" tabindex="-1" bind:this={heading}>{textIn(catalog, "screen.trash")}</h1>
  <p class="intro">{textIn(catalog, "trash.intro")}</p>
  {#if lists.empty}
    <p class="line">{textIn(catalog, "trash.empty")}</p>
  {:else}
    <TrashSection
      heading="trash.folders"
      list={lists.folders}
      itemOf={(value: FolderDocument) => folderItem(value)}
      {narrow}
      {names}
      {ports}
      onRecover={(item) => void recover(ports, item, (done) => lists.recovered(done))}
    />
    <TrashSection
      heading="trash.entries"
      list={lists.entries}
      itemOf={(value: EntryDocument) => entryItem(value)}
      {narrow}
      {names}
      {ports}
      onRecover={(item) => void recover(ports, item, (done) => lists.recovered(done))}
    />
  {/if}
</div>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .title:focus {
    outline: none;
  }

  .intro,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
