<!--
  Folders (NAV-18, NAV-16.3, NAV-12.3): at 1 024 px or more the start column with the tree; the
  `h1` of the open folder, or `screen.folders` at the top, and the toolbar; its path, which the top
  bar shows (NAV-21.1) and under 640 px the Link to its parent; the
  contents as a list or as cards, the choice kept for the visit; the menu of each item and its
  dialogs. Under 1 024 px a tree that cannot be read shows its Error state above the list, whose
  folders it holds (NAV-18.5). Opening a folder moves the focus to its `h1`; the place of an entry draws its row first,
  selected, with the focus on it (NAV-18.7, NAV-16.3).
-->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";

  import {
    Breadcrumb,
    ErrorState,
    Staged,
    afterPaint,
    catalogInUse,
    textIn,
    type Shown,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
  import { createFolder } from "./acts";
  import { ItemActions, type DialogDone } from "./actions.svelte";
  import Contents from "./Contents.svelte";
  import DialogHost from "./DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "./done";
  import ImportDialog from "./ImportDialog.svelte";
  import { entryItem, idOf, keyOf, nameOf, nothingToDo, type LibraryItem } from "./items";
  import { FolderListing } from "./listing.svelte";
  import { FolderNames } from "./names.svelte";
  import NameDialog from "./NameDialog.svelte";
  import { ChangesOffered } from "./offered.svelte";
  import type { FolderPorts } from "./ports";
  import { focusFirstOf } from "./sight";
  import Toolbar from "./Toolbar.svelte";
  import TreeColumn from "./TreeColumn.svelte";
  import { touchedBy } from "./touched";
  import { pathTo } from "./tree";
  import type { VisitView } from "./visit.svelte";

  /** The properties of Folders. */
  interface Properties {
    /** What the screen is drawn with. */
    ports: FolderPorts;
    /** The open folder, as the address read it; none at the top. */
    folder?: FolderDocument | undefined;
    /** The entry whose place is shown, if any. */
    placed?: EntryDocument | undefined;
    /** How the items are drawn, kept for the visit and nowhere else. */
    visit: VisitView;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  /** The folders of the library, kept for the visit. */
  const library = untrack(() => properties.visit.folders(ports));
  const listing = new FolderListing(
    ports,
    untrack(() => properties.folder?.id),
    library,
    untrack(() => properties.placed),
  );
  const names = new FolderNames(ports.calls);
  const actions = new ItemActions(ports, () => void listing.load());
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  let content: HTMLElement | undefined = $state();
  let creating = $state(false);
  let importing = $state(false);
  /** How many of the person's acts are being read again. */
  let refreshing = $state(0);
  const offered = new ChangesOffered(ports, {
    listing: () => listing,
    isActing: () => actions.dialog !== undefined || creating || importing || refreshing > 0,
    shown: (keys, seek) => void focusItems(keys, seek),
    unread: () => ports.again(),
  });

  const width = $derived(widthOf(viewportWidth));
  const narrow = $derived(width === "narrow");
  const withTree = $derived(width === "computer" || width === "wide");
  const open = $derived(properties.folder);
  const title = $derived(open?.name ?? textIn(catalog, "screen.folders"));
  const atTop = $derived(open === undefined);
  const parentMay = $derived(open?.may ?? ports.may);
  const mayTrash = $derived(ports.may.includes("delete"));
  /** Whether what is on the screen needs every folder: the tree of the screen, or that of Move. */
  const needsEvery = $derived(
    withTree || atTop || actions.dialog?.kind === "move" || actions.dialog?.kind === "access",
  );
  const path = $derived.by(() => {
    const top = { name: "screen.folders" as Shown, href: ports.places.folder() };
    const folders = open === undefined ? [] : pathTo(library.tree, open.id);
    return [
      top,
      ...folders.map((each) => ({
        name: { content: each.name },
        href: ports.places.folder(each.id),
      })),
    ];
  });

  $effect(() => {
    ports.showPath(path);
  });

  $effect(() => {
    const has = withTree;
    untrack(() => void library.open(open, has));
  });

  $effect(() => {
    if (needsEvery) {
      library.follow();
    } else {
      library.leave();
    }
  });

  onMount(() => {
    offered.open(open?.id);
    void listing.load().then(focusFirst);
  });

  onDestroy(() => {
    offered.stop();
    library.leave();
  });

  /** Moves the focus to the placed entry, or to the `h1` (NAV-16.3, NAV-18.7). */
  async function focusFirst(): Promise<void> {
    const { placed } = properties;
    await focusItems(placed === undefined ? [] : [keyOf(entryItem(placed))], nothingToDo);
  }

  /** Moves the focus to the first of the items `keys`, or to the `h1` without any (NAV-21.17). */
  async function focusItems(keys: readonly string[], seek: (key: string) => void): Promise<void> {
    await tick();
    if (content !== undefined && !(await focusFirstOf(content, keys, seek))) {
      heading?.focus();
    }
  }

  /** Does `reading`, which reads again what an act of the person changed. */
  async function reread(reading: () => Promise<void>): Promise<void> {
    refreshing += 1;
    try {
      await reading();
    } finally {
      refreshing -= 1;
    }
    offered.renewed();
  }

  /** Reads again what an act changed, from the item `before` it to the one `after` it. */
  function refresh(before: LibraryItem, after: LibraryItem): Promise<void> {
    return reread(() =>
      after.kind === "folder" ? library.touched(touchedBy(before, after)) : listing.load(),
    );
  }

  /** Gives the focus back to the menu button of the item named `name`, once drawn (NAV-19.1). */
  async function focusMenuNamed(name: string): Promise<void> {
    await tick();
    const label = textIn(catalog, { key: "item.menu", arguments: { name } });
    document
      .querySelector<HTMLElement>(`[aria-haspopup="menu"][aria-label="${CSS.escape(label)}"]`)
      ?.focus();
  }

  /** Shows what the act `finished` did to the item `before` (NAV-19.1, NAV-19.8). */
  function done(finished: DialogDone, before: LibraryItem): void {
    actions.close();
    void focusMenuNamed(nameOf(finished.item));
    // The dialog goes first: the list, the notice and the tree change in a task of their own.
    afterPaint(() => show(finished, before));
  }

  /** Says what the act `finished` did, and reads again what it changed. */
  function show(finished: DialogDone, before: LibraryItem): void {
    const said = saidAfter(finished);
    if (said !== undefined) {
      ports.voice.done(said);
    } else {
      const left = idOf(finished.item).text;
      listing.entries.remove((entry) => entry.id.text === left);
      noticeDeleted(ports, finished.item, (back) => void refresh(back, back));
    }
    void refresh(before, finished.item);
  }

  /** The folder created: it is said and the tree and the list show it (NAV-19.2). */
  async function created(item: LibraryItem): Promise<void> {
    creating = false;
    ports.voice.done({ key: "dialog.folder.created", arguments: { name: nameOf(item) } });
    await reread(() => library.touched([open?.id]));
    await tick();
    content
      ?.querySelector<HTMLElement>(`a[href="${CSS.escape(ports.places.folder(idOf(item)))}"]`)
      ?.focus();
  }

  /** The entry imported: its place opens and it is said (NAV-19.9). */
  function imported(entry: EntryDocument): void {
    importing = false;
    ports.voice.done({ key: "dialog.imported", arguments: { name: entry.name } });
    ports.open(ports.places.entry(entry));
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen" data-tree={withTree ? "" : undefined}>
  {#if withTree}
    <TreeColumn
      tree={library.drawn}
      failure={library.failure}
      folder={open?.id}
      trash={mayTrash ? ports.places.trash : undefined}
      onChoose={(chosen) => ports.open(ports.places.folder(chosen.id))}
      onOpen={(folder) => void library.foldersOf(folder)}
      onRetry={() => void library.retry()}
    />
  {/if}
  <div class="main ceyx-part" bind:this={content}>
    {#if narrow}<Breadcrumb {path} nested={properties.folder !== undefined} />{/if}
    <div class="ceyx-head">
      <h1 class="ceyx-title" tabindex="-1" bind:this={heading}>{title}</h1>
      <Toolbar
        newFolder={open?.may.includes("folders") ?? (atTop && ports.may.includes("folders"))}
        importing={open?.may.includes("create") ?? false}
        view={properties.visit.view}
        {narrow}
        trash={!withTree && mayTrash ? ports.places.trash : undefined}
        onNewFolder={() => (creating = true)}
        onImport={() => (importing = true)}
        onView={(view) => (properties.visit.view = view)}
      />
    </div>
    {#if !withTree && library.failure !== undefined}
      <ErrorState
        cause={library.failure.cause}
        requestId={library.failure.requestId}
        onRetry={() => void library.retry()}
      />
    {/if}
    <Staged>
      <Contents
        {listing}
        folderName={title}
        view={properties.visit.view}
        {narrow}
        mayCreate={open?.may.includes("create") ?? false}
        {parentMay}
        {names}
        news={offered}
        {ports}
        onAct={(item, act) => actions.act(item, act)}
        onImport={() => (importing = true)}
      />
    </Staged>
  </div>
</div>

{#if actions.dialog !== undefined}
  <DialogHost
    dialog={actions.dialog}
    tree={library.drawn}
    onOpenLevel={(folder) => void library.foldersOf(folder)}
    {ports}
    onDone={done}
    onClose={() => void focusMenuNamed(actions.close())}
  />
{/if}
{#if creating}
  <NameDialog
    title={{ key: "dialog.folder.title", arguments: { name: title } }}
    icon="folder-plus"
    act="dialog.folder.create"
    initial=""
    send={(name) => createFolder(ports.calls, name, open?.id)}
    onDone={(item) => void created(item)}
    onClose={() => (creating = false)}
  />
{/if}
{#if importing && open !== undefined}
  <ImportDialog
    folder={open.id}
    folderName={open.name}
    {ports}
    onDone={imported}
    onClose={() => (importing = false)}
  />
{/if}

<style>
  .screen {
    display: flex;
    align-items: flex-start;
    gap: var(--space-32);
    min-inline-size: 0;
  }

  .main {
    flex: 1;
  }
</style>
