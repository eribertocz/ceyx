<!--
  The area Folders of Administration (NAV-15.3, NAV-21.10, ADM-3.5, ADM-1.3): every folder, the
  personal folders of everyone included, with who has access to it; an open folder's items as a List
  with columns (name, kind, last published) in its place, with the Button that goes back to the
  folder above or to the list; and the menu of an item and its dialogs as in the Folders screen,
  with the rights of an administrator. A change of grants shows what it would change first. The
  area stays at `/admin/folders`: a folder opens in its place, with no step of the history.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import {
    Button,
    EmptyState,
    ErrorState,
    LoadMore,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { FolderDocument } from "../../server_client/calls/index";
  import type { KnownPeople } from "../people/known.svelte";
  import type { PersonalFolder } from "../people/person";
  import ReassignDialog from "../people/ReassignDialog.svelte";
  import { createFolder } from "./acts";
  import { ItemActions, type DialogDone } from "./actions.svelte";
  import { countOf } from "./dates";
  import DialogHost from "./DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "./done";
  import EveryFolder from "./EveryFolder.svelte";
  import ItemList from "./ItemList.svelte";
  import { nameOf, type LibraryItem } from "./items";
  import { FolderListing } from "./listing.svelte";
  import NameDialog from "./NameDialog.svelte";
  import { PAGE_SIZE } from "./paged.svelte";
  import type { FolderPorts } from "./ports";

  /** The properties of the area Folders. */
  interface Properties {
    /** What the area is drawn with. */
    ports: FolderPorts;
    /** The people whose names Administration knows. */
    known: KnownPeople;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const tree = new FolderListing(ports, undefined);
  let listing = $state(new FolderListing(ports, undefined));
  let open: FolderDocument | undefined = $state.raw();
  let creating = $state(false);
  let reassigning: { readonly folder: PersonalFolder; readonly name: string } | undefined =
    $state.raw();
  let area: HTMLElement | undefined = $state();
  let viewportWidth = $state(globalThis.innerWidth);
  const actions = new ItemActions(ports, () => void refresh());
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const name = $derived(open?.name ?? textIn(catalog, "folders.top"));
  const read = $derived(tree.tree.kind === "read" ? tree.tree.tree : undefined);
  /** The folder above the open one, where its Button goes back to; the list when it has none. */
  const above = $derived(open?.parent === undefined ? undefined : read?.byId.get(open.parent.text));

  onMount(() => {
    void tree.readTreeOfEveryone();
  });

  /** Opens `folder` in the place of the list, or the list itself, and moves the focus there. */
  async function choose(folder: FolderDocument | undefined): Promise<void> {
    const left = open;
    open = folder;
    if (folder !== undefined) {
      listing = new FolderListing(ports, folder.id);
      listing.tree = tree.tree;
      void listing.entries.load();
    }
    await tick();
    const back = area?.querySelector<HTMLElement>("[data-back] button") ?? undefined;
    const row =
      left === undefined
        ? undefined
        : area?.querySelector<HTMLElement>(`[data-item="${CSS.escape(left.id.text)}"] button`);
    (folder === undefined ? row : back)?.focus();
  }

  /** Reads the tree and the list again, after an act changed them. */
  async function refresh(): Promise<void> {
    await tree.readTreeOfEveryone();
    listing.tree = tree.tree;
    await (open === undefined ? undefined : listing.entries.load());
  }

  /** Gives the focus back to the menu button of the item named `name`, once drawn (NAV-19.1). */
  async function focusMenuNamed(name: string): Promise<void> {
    await tick();
    const label = textIn(catalog, { key: "item.menu", arguments: { name } });
    document
      .querySelector<HTMLElement>(`[aria-haspopup="menu"][aria-label="${CSS.escape(label)}"]`)
      ?.focus();
  }

  /** Shows what the act `finished` did. */
  function done(finished: DialogDone): void {
    actions.close();
    void focusMenuNamed(nameOf(finished.item));
    const said = saidAfter(finished);
    if (said === undefined) {
      noticeDeleted(ports, finished.item, () => void refresh());
    } else {
      ports.voice.done(said);
    }
    void refresh();
  }

  /** The folder created, said. */
  function created(item: LibraryItem): void {
    creating = false;
    ports.voice.done({ key: "dialog.folder.created", arguments: { name: nameOf(item) } });
    void refresh();
  }

  /** Opens the dialog that gives the personal folder `folder` to another person (NAV-15.4). */
  function reassign(folder: FolderDocument): void {
    [reassigning] = tree.personal
      .filter((each) => each.folder.text === folder.id.text)
      .map((each) => ({ folder: each, name: folder.name }));
  }

  /** The dialog closed, and whether the folder was given. */
  function reassigned(name: string, changed: boolean): void {
    reassigning = undefined;
    if (changed) {
      void refresh();
    }
    void focusMenuNamed(name);
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-part" bind:this={area}>
  <div class="ceyx-head">
    {#if open === undefined}
      <h2 class="ceyx-heading" id="area-heading">{textIn(catalog, "admin.area.folders")}</h2>
    {:else}
      <div class="ceyx-stack" data-back>
        <span>
          <Button
            text={above === undefined ? "admin.area.folders" : { content: above.name }}
            icon="list-tree"
            emphasis="quiet"
            onActivate={() => void choose(above)}
          />
        </span>
        <h2 class="ceyx-heading" id="area-heading">{open.name}</h2>
      </div>
    {/if}
    {#if open === undefined || open.may.includes("folders")}
      <Button
        text="folders.new_folder"
        icon="folder-plus"
        emphasis="primary"
        onActivate={() => (creating = true)}
      />
    {/if}
  </div>
  {#if tree.tree.kind === "failed"}
    <ErrorState
      cause={tree.tree.failure.cause}
      requestId={tree.tree.failure.requestId}
      onRetry={() => void tree.readTreeOfEveryone()}
    />
  {:else if open === undefined}
    <EveryFolder
      tree={read}
      {ports}
      {narrow}
      onOpen={(folder) => void choose(folder)}
      onAct={(item, act) => actions.act(item, act)}
      onReassign={reassign}
    />
  {:else if listing.entries.state === "failed" && listing.entries.failure !== undefined}
    <ErrorState
      cause={listing.entries.failure.cause}
      requestId={listing.entries.failure.requestId}
      onRetry={() => void listing.entries.load()}
    />
  {:else if listing.entries.state === "ready" && listing.rows.length === 0}
    <EmptyState place="list" icon="folder-open" cause="folders.empty" />
  {:else}
    <ItemList
      folderName={name}
      items={listing.rows}
      order={listing.order}
      onOrder={(order) => void listing.sort(order)}
      selected={[]}
      {narrow}
      parentMay={open.may}
      lists={ports.lists()}
      onAct={(item, act) => actions.act(item, act)}
      loading={listing.entries.state === "loading" && listing.rows.length === 0}
    />
    {#if listing.entries.after !== undefined && listing.entries.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, ports.formats)}
        onLoad={async () => countOf(await listing.entries.more(), ports.formats)}
        announce={(words) => ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</div>

{#if actions.dialog !== undefined}
  <DialogHost
    dialog={actions.dialog}
    tree={tree.tree}
    {ports}
    onDone={done}
    onClose={() => void focusMenuNamed(actions.close())}
  />
{/if}
{#if creating}
  <NameDialog
    title={{ key: "dialog.folder.title", arguments: { name } }}
    icon="folder-plus"
    act="dialog.folder.create"
    initial=""
    send={(typed) => createFolder(ports.calls, typed, open?.id)}
    onDone={created}
    onClose={() => (creating = false)}
  />
{/if}
{#if reassigning !== undefined}
  {@const { folder, name: named } = reassigning}
  <ReassignDialog
    {folder}
    {ports}
    known={properties.known}
    onClose={(changed) => reassigned(named, changed)}
  />
{/if}
