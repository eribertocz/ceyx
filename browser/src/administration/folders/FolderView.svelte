<!--
  Folders (NAV-18, NAV-16.3, NAV-12.3): at 1 024 px or more the start column with the tree; the
  `h1` of the open folder, or `screen.folders` at the top, and its Breadcrumb; the toolbar; the
  contents as a list or as cards, the choice kept for the visit; the menu of each item and its
  dialogs. Under 1 024 px a tree that cannot be read shows its Error state above the list, whose
  folders it holds (NAV-18.5). Opening a folder moves the focus to its `h1`; the place of an entry draws its row first,
  selected, with the focus on it (NAV-18.7, NAV-16.3).
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import { Breadcrumb, ErrorState, catalogInUse, textIn, type Shown } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { EntryDocument, FolderDocument } from "../../server_client/calls/index";
  import { createFolder } from "./acts";
  import { ItemActions, type DialogDone } from "./actions.svelte";
  import Contents from "./Contents.svelte";
  import DialogHost from "./DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "./done";
  import ImportDialog from "./ImportDialog.svelte";
  import { idOf, keyOf, nameOf, type LibraryItem } from "./items";
  import { FolderListing } from "./listing.svelte";
  import { FolderNames } from "./names.svelte";
  import NameDialog from "./NameDialog.svelte";
  import type { FolderPorts } from "./ports";
  import Toolbar from "./Toolbar.svelte";
  import TreeColumn from "./TreeColumn.svelte";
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
    /** The level of the heading of the open folder: 1 on its screen, 3 in Administration. */
    level?: 1 | 3;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const listing = new FolderListing(
    ports,
    untrack(() => properties.folder?.id),
    untrack(() => properties.placed),
  );
  const names = new FolderNames(ports.calls);
  const actions = new ItemActions(ports, () => void refresh());
  let viewportWidth = $state(globalThis.innerWidth);
  let heading: HTMLElement | undefined = $state();
  let content: HTMLElement | undefined = $state();
  let creating = $state(false);
  let importing = $state(false);

  const width = $derived(widthOf(viewportWidth));
  const narrow = $derived(width === "narrow");
  const withTree = $derived(width === "computer" || width === "wide");
  const open = $derived(properties.folder);
  const title = $derived(open?.name ?? textIn(catalog, "screen.folders"));
  const atTop = $derived(open === undefined);
  const parentMay = $derived(open?.may ?? ports.may);
  const mayTrash = $derived(ports.may.includes("delete"));
  const tree = $derived(listing.tree.kind === "read" ? listing.tree.tree : undefined);
  const path = $derived.by(() => {
    const top = { name: "screen.folders" as Shown, href: ports.places.folder() };
    const folders = open === undefined || tree === undefined ? [] : pathTo(tree, open.id);
    return [
      top,
      ...folders.map((each) => ({
        name: { content: each.name },
        href: ports.places.folder(each.id),
      })),
    ];
  });

  onMount(() => {
    void listing.open().then(focusFirst);
  });

  /** Moves the focus to the placed entry, or to the `h1` (NAV-16.3, NAV-18.7). */
  async function focusFirst(): Promise<void> {
    await tick();
    const placed = properties.placed;
    const row =
      placed === undefined
        ? undefined
        : content?.querySelector<HTMLElement>(
            `[data-item="${CSS.escape(keyOf({ kind: "entry", entry: placed }))}"]`,
          );
    [row, heading].find((each) => each instanceof HTMLElement)?.focus();
  }

  /** Reads the tree and the entries again, after an act changed them. */
  async function refresh(): Promise<void> {
    await Promise.all([
      listing.readTree(),
      open === undefined ? undefined : listing.entries.load(),
    ]);
  }

  /** Gives the focus back to the menu button of the item named `name`, once drawn (NAV-19.1). */
  async function focusMenuNamed(name: string): Promise<void> {
    await tick();
    const label = textIn(catalog, { key: "item.menu", arguments: { name } });
    document
      .querySelector<HTMLElement>(`[aria-haspopup="menu"][aria-label="${CSS.escape(label)}"]`)
      ?.focus();
  }

  /** Shows what the act `done` did (NAV-19.1, NAV-19.8). */
  function done(finished: DialogDone): void {
    actions.close();
    void focusMenuNamed(nameOf(finished.item));
    const said = saidAfter(finished);
    if (said !== undefined) {
      ports.voice.say(said);
    } else {
      const left = idOf(finished.item).text;
      listing.entries.remove((entry) => entry.id.text === left);
      noticeDeleted(ports, finished.item, () => void refresh());
    }
    void refresh();
  }

  /** The folder created: it is said and the tree and the list show it (NAV-19.2). */
  async function created(item: LibraryItem): Promise<void> {
    creating = false;
    ports.voice.say({ key: "dialog.folder.created", arguments: { name: nameOf(item) } });
    await listing.readTree();
    await tick();
    content
      ?.querySelector<HTMLElement>(`a[href="${CSS.escape(ports.places.folder(idOf(item)))}"]`)
      ?.focus();
  }

  /** The entry imported: its place opens and it is said (NAV-19.9). */
  function imported(entry: EntryDocument): void {
    importing = false;
    ports.voice.say({ key: "dialog.imported", arguments: { name: entry.name } });
    ports.open(ports.places.entry(entry));
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen" data-tree={withTree ? "" : undefined}>
  {#if withTree}
    <TreeColumn
      tree={listing.tree}
      folder={open?.id}
      trash={mayTrash ? ports.places.trash : undefined}
      onChoose={(chosen) => ports.open(ports.places.folder(chosen.id))}
      onRetry={() => void listing.readTree()}
    />
  {/if}
  <div class="main" bind:this={content}>
    <svelte:element
      this={`h${String(properties.level ?? 1)}`}
      class="title"
      tabindex="-1"
      bind:this={heading}
    >
      {title}
    </svelte:element>
    <Breadcrumb {path} />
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
    {#if !withTree && listing.tree.kind === "failed"}
      <ErrorState
        cause={listing.tree.failure.cause}
        requestId={listing.tree.failure.requestId}
        onRetry={() => void listing.readTree()}
      />
    {/if}
    <Contents
      {listing}
      folderName={title}
      view={properties.visit.view}
      {narrow}
      mayCreate={open?.may.includes("create") ?? false}
      {parentMay}
      {names}
      {ports}
      onAct={(item, act) => actions.act(item, act)}
      onImport={() => (importing = true)}
    />
  </div>
</div>

{#if actions.dialog !== undefined}
  <DialogHost
    dialog={actions.dialog}
    tree={listing.tree}
    {ports}
    onDone={done}
    onClose={() => void focusMenuNamed(actions.close())}
  />
{/if}
{#if creating}
  <NameDialog
    title={{ key: "dialog.folder.title", arguments: { name: title } }}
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
    gap: var(--space-24);
    min-inline-size: 0;
  }

  .main {
    display: flex;
    flex: 1;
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
</style>
