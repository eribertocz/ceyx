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
    ErrorState,
    ListWithColumns,
    LoadMore,
    MenuButton,
    SegmentedControl,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import { Icon } from "../../icons";
  import type { EntryDocument } from "../../server_client/calls/index";
  import { countOf } from "../folders/dates";
  import { recover } from "../folders/done";
  import { entryItem, kindTextOf, nothingToDo } from "../folders/items";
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

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: {
      cause: "admin.library.empty",
      action: "common.retry",
      onAction: nothingToDo,
    },
  } as const;

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const names = new FolderNames(ports.calls);
  let shown: LibraryShown = $state("all");
  let list = $state(libraryList(ports.calls, "all"));
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const columns = $derived(
    narrow
      ? [{ key: "name" as const, header: "folders.name" as const }]
      : [
          { key: "name" as const, header: "folders.name" as const },
          { key: "kind" as const, header: "folders.kind" as const },
          { key: "folder" as const, header: "admin.library.folder" as const },
          { key: "published" as const, header: "folders.last_published" as const },
        ],
  );

  onMount(() => {
    void list.load();
  });

  /** Shows `next`: every entry, or the trash bin of everyone. */
  function show(next: LibraryShown): void {
    shown = next;
    list = libraryList(ports.calls, next);
    void list.load();
  }

  /** The name of the folder of `entry`, or the one it came from in the trash bin. */
  function folderOf(entry: EntryDocument): string {
    return names.nameOrTop(folderOfEntry(entry), textIn(catalog, "folders.top"));
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="area">
  <SegmentedControl
    label="admin.library.show"
    options={[
      { value: "all", text: "admin.library.all" },
      { value: "trash", text: "admin.library.trash" },
    ]}
    value={shown}
    onChoose={show}
  />
  {#if list.state === "failed" && list.failure !== undefined}
    <ErrorState
      cause={list.failure.cause}
      requestId={list.failure.requestId}
      onRetry={() => void list.load()}
    />
  {:else if list.state === "ready" && list.items.length === 0}
    <p class="line">
      {textIn(catalog, shown === "trash" ? "admin.library.trash.empty" : "admin.library.empty")}
    </p>
  {:else}
    <ListWithColumns
      label={shown === "trash" ? "admin.library.trash" : "admin.library.all"}
      {columns}
      items={list.items}
      keyOf={(entry: EntryDocument) => entry.id.text}
      loading={list.state === "loading"}
      {...EMPTY_STATE}
    >
      {#snippet cell(entry: EntryDocument, column: Column)}
        {#if column === "name"}
          <span class="name">
            <Icon name="layout-dashboard" />
            <span class="text">
              <span>{entry.name}</span>
              {#if narrow}<span class="under">
                  {textIn(catalog, kindTextOf(entryItem(entry)))}
                </span>{/if}
            </span>
          </span>
          <MenuButton
            text={{ key: "item.menu", arguments: { name: entry.name } }}
            icon="ellipsis"
            acts={libraryActs(entry, shown, ports.places.folder)}
            onAct={() =>
              void recover(ports, entryItem(entry), () =>
                list.remove((each) => each.id.text === entry.id.text),
              )}
          />
        {:else if column === "kind"}
          {textIn(catalog, kindTextOf(entryItem(entry)))}
        {:else if column === "folder"}
          {folderOf(entry)}
        {:else}
          {textIn(catalog, "folders.never_published")}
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

<style>
  .area {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .under,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }

  .under {
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>
