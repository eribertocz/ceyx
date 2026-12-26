<!--
  The Trash bin at `/trash` (NAV-20): the `h1` `screen.trash` and the line `trash.intro`, then the
  sections `trash.folders` and `trash.entries`; with no row in both, the one card `trash.empty`.
  Recovering a row sends `recover` or `recover_folder` at once; done, the row leaves the list and
  the polite live region says `trash.recovered` with the Link `trash.recovered.show`; refused, a
  negative Notice with the text of the code (NAV-20.3). Opening it moves the focus to its `h1`.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import { EmptyState, Staged, afterPaint, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
  import { recover } from "./done";
  import { entryItem, folderItem, keyOf, type LibraryItem } from "./items";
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
  /** The items being recovered, by their key. */
  const recovering = new Set<string>();
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  let screen: HTMLElement | undefined = $state();
  const narrow = $derived(widthOf(viewportWidth) === "narrow");

  $effect(() => {
    const folders = lists.folders.items;
    untrack(() => {
      for (const folder of folders) {
        names.know(folder.id, folder.name);
      }
    });
  });

  /**
   * Recovers `item`, once however often it is pressed (UXQ-1.6): its row leaves, and the focus goes to the Button of the row that takes its
   * place, else to the heading (DSG-5.8).
   */
  async function bringBack(item: LibraryItem): Promise<void> {
    if (recovering.has(keyOf(item))) {
      return;
    }
    recovering.add(keyOf(item));
    const buttons = (): HTMLElement[] => [
      ...(screen?.querySelectorAll<HTMLElement>("[data-key] button") ?? []),
    ];
    const index = buttons().findIndex((button) => button === document.activeElement);
    await recover(ports, item, (done) => {
      lists.recovered(done);
    });
    recovering.delete(keyOf(item));
    await tick();
    if (index >= 0 && !buttons().some((button) => button === document.activeElement)) {
      (buttons()[Math.min(index, buttons().length - 1)] ?? heading)?.focus();
    }
  }

  // The entries stand under the folders, however many they are: drawn once those are there, they
  // never move (UXQ-1.2).
  let areFoldersRead = $state(false);
  $effect(() => {
    areFoldersRead ||= lists.folders.state !== "loading";
  });

  onMount(() => {
    void lists.open();
    // Once painted: before, the focus would lay the screen out in the task that draws it.
    return afterPaint(() => heading?.focus());
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-screen" bind:this={screen}>
  <div class="ceyx-stack">
    <h1 class="ceyx-title" tabindex="-1" bind:this={heading}>{textIn(catalog, "screen.trash")}</h1>
    <p class="ceyx-muted">{textIn(catalog, "trash.intro")}</p>
  </div>
  {#if lists.empty}
    <EmptyState place="list" icon="trash" cause="trash.empty" />
  {:else}
    <TrashSection
      heading="trash.folders"
      list={lists.folders}
      itemOf={(value: FolderDocument) => folderItem(value)}
      {narrow}
      {names}
      {ports}
      onRecover={(item) => void bringBack(item)}
    />
    {#if areFoldersRead}
      <Staged>
        <TrashSection
          heading="trash.entries"
          list={lists.entries}
          itemOf={(value: EntryDocument) => entryItem(value)}
          {narrow}
          {names}
          {ports}
          onRecover={(item) => void bringBack(item)}
        />
      </Staged>
    {/if}
  {/if}
</div>
