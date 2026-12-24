<!--
  The area Library of Administration (NAV-15.5, NAV-15.9): a List with columns of every entry
  (name, kind, folder, last published); the Segmented control `admin.library.show` chooses between
  `admin.library.all` and `admin.library.trash`, the trash bin of everyone. The menu of a row holds
  `admin.library.open_folder`, which opens its folder in Folders, and, in the trash bin,
  `admin.library.recover`. With nothing, `admin.library.empty` or `admin.library.trash.empty`.
  Under 640 px a row is the name with the kind under it; the menu keeps only its acts.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    EmptyState,
    ErrorState,
    ListWithColumns,
    LoadMore,
    MenuButton,
    SegmentedControl,
    Tile,
    afterPaint,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { EntryDocument } from "../../server_client/calls/index";
  import AreaHead from "../areas/AreaHead.svelte";
  import { countOf } from "../folders/dates";
  import { recover } from "../folders/done";
  import { entryItem, kindTextOf } from "../folders/items";
  import { FolderNames } from "../folders/names.svelte";
  import { PAGE_SIZE } from "../folders/paged.svelte";
  import type { FolderPorts } from "../folders/ports";
  import { folderOfEntry, libraryActs, libraryList, type LibraryShown } from "./library.svelte";

  /** A column of the list. */
  type Column = "name" | "kind" | "folder" | "published";

  /** The properties of the area Library. */
  interface Properties {
    /** What the area is drawn with. */
    ports: FolderPorts;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const names = new FolderNames(ports.calls);
  let shown: LibraryShown = $state("all");
  /** What the list holds: it follows the choice a paint later, which answers first (UXQ-1.3). */
  let listed: LibraryShown = $state("all");
  let cancel = (): void => undefined;
  let list = $state(libraryList(ports.calls, "all"));
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const columns = $derived(
    narrow
      ? [{ key: "name" as const, header: "folders.name" as const }]
      : [
          { key: "name" as const, header: "folders.name" as const, width: "wide" as const },
          { key: "kind" as const, header: "folders.kind" as const, width: "narrow" as const },
          { key: "folder" as const, header: "admin.library.folder" as const },
          { key: "published" as const, header: "folders.last_published" as const },
        ],
  );

  onMount(() => {
    void list.load();
    return () => {
      cancel();
    };
  });

  /** Shows `next`: every entry, or the trash bin of everyone. */
  function show(next: LibraryShown): void {
    shown = next;
    cancel();
    cancel = afterPaint(() => {
      listed = next;
      list = libraryList(ports.calls, next);
      void list.load();
    });
  }

  /** The name of the folder of `entry`, or the one it came from in the trash bin. */
  function folderOf(entry: EntryDocument): string {
    return names.nameOrTop(folderOfEntry(entry), textIn(catalog, "folders.top"));
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-part">
  <AreaHead area="library">
    <SegmentedControl
      label="admin.library.show"
      options={[
        { value: "all", text: "admin.library.all" },
        { value: "trash", text: "admin.library.trash" },
      ]}
      value={shown}
      labelLook="hidden"
      onChoose={show}
    />
  </AreaHead>
  {#if list.state === "failed" && list.failure !== undefined}
    <ErrorState
      cause={list.failure.cause}
      requestId={list.failure.requestId}
      onRetry={() => void list.load()}
    />
  {:else if list.state === "ready" && list.items.length === 0}
    <EmptyState
      place="list"
      icon={listed === "trash" ? "trash" : "library"}
      cause={listed === "trash" ? "admin.library.trash.empty" : "admin.library.empty"}
    />
  {:else}
    <ListWithColumns
      label={listed === "trash" ? "admin.library.trash" : "admin.library.all"}
      {columns}
      items={list.items}
      keyOf={(entry: EntryDocument) => entry.id.text}
      loading={list.state === "loading"}
    >
      {#snippet lead()}<Tile icon="layout-dashboard" />{/snippet}
      {#snippet acts(entry: EntryDocument)}
        <MenuButton
          text={{ key: "item.menu", arguments: { name: entry.name } }}
          icon="ellipsis"
          look="quiet"
          acts={libraryActs(entry, listed, ports.places.folder)}
          onAct={() =>
            void recover(ports, entryItem(entry), () =>
              list.remove((each) => each.id.text === entry.id.text),
            )}
        />
      {/snippet}
      {#snippet cell(entry: EntryDocument, column: Column)}
        {#if column === "name"}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{entry.name}</span>
            {#if narrow}
              <span class="ceyx-second">{textIn(catalog, kindTextOf(entryItem(entry)))}</span>
            {/if}
          </span>
        {:else}
          <span class="ceyx-second">
            {#if column === "kind"}
              {textIn(catalog, kindTextOf(entryItem(entry)))}
            {:else if column === "folder"}
              {folderOf(entry)}
            {:else}
              {textIn(catalog, "folders.never_published")}
            {/if}
          </span>
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if list.after !== undefined && list.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, ports.formats)}
        onLoad={async () => countOf(await list.more(), ports.formats)}
        announce={(words) => ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</div>
