<!--
  The area Folders of Administration (NAV-15.3, ADM-3.5, ADM-1.3): the Tree of every folder, the
  personal folders of everyone included, at the start side, above the list under 1 024 px; the open folder's items as a List with columns (name,
  kind, last published); and the menu of an item and its dialogs as in the Folders screen, with the
  rights of an administrator. A change of grants shows what it would change first. The area stays
  at `/admin/folders`: the tree opens a folder in its place, with no step of the history.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import { Button, ErrorState, LoadMore, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { FolderDocument } from "../../server_client/calls/index";
  import { createFolder } from "./acts";
  import { ItemActions, type DialogDone } from "./actions.svelte";
  import { countOf } from "./dates";
  import DialogHost from "./DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "./done";
  import ItemList from "./ItemList.svelte";
  import { nameOf, type LibraryItem } from "./items";
  import { FolderListing } from "./listing.svelte";
  import NameDialog from "./NameDialog.svelte";
  import { PAGE_SIZE } from "./paged.svelte";
  import type { FolderPorts } from "./ports";
  import TreeColumn from "./TreeColumn.svelte";

  /** The properties of the area Folders. */
  interface Properties {
    /** What the area is drawn with. */
    ports: FolderPorts;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const ports = untrack(() => properties.ports);
  const tree = new FolderListing(ports, undefined);
  let listing = $state(new FolderListing(ports, undefined));
  let open: FolderDocument | undefined = $state();
  let creating = $state(false);
  let viewportWidth = $state(globalThis.innerWidth);
  const actions = new ItemActions(ports, () => void refresh());
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const stacked = $derived(
    widthOf(viewportWidth) === "narrow" || widthOf(viewportWidth) === "medium",
  );
  const name = $derived(open?.name ?? textIn(catalog, "folders.top"));

  onMount(() => {
    void tree.readTreeOfEveryone();
  });

  /** Opens `folder` in the place of the list. */
  function choose(folder: FolderDocument): void {
    open = folder;
    listing = new FolderListing(ports, folder.id);
    listing.tree = tree.tree;
    void listing.entries.load();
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
      ports.voice.say(said);
    }
    void refresh();
  }

  /** The folder created, said. */
  function created(item: LibraryItem): void {
    creating = false;
    ports.voice.say({ key: "dialog.folder.created", arguments: { name: nameOf(item) } });
    void refresh();
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="area" data-stacked={stacked ? "" : undefined}>
  <TreeColumn
    tree={tree.tree}
    folder={open?.id}
    trash={undefined}
    onChoose={choose}
    onRetry={() => void tree.readTreeOfEveryone()}
  />
  <div class="list">
    {#if open === undefined || open.may.includes("folders")}
      <span class="toolbar">
        <Button text="folders.new_folder" icon="folder-plus" onActivate={() => (creating = true)} />
      </span>
    {/if}
    {#if open !== undefined}
      {#if listing.entries.state === "failed" && listing.entries.failure !== undefined}
        <ErrorState
          cause={listing.entries.failure.cause}
          requestId={listing.entries.failure.requestId}
          onRetry={() => void listing.entries.load()}
        />
      {:else if listing.entries.state === "ready" && listing.rows.length === 0}
        <p class="line">{textIn(catalog, "folders.empty")}</p>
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
    {/if}
  </div>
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
    act="dialog.folder.create"
    initial=""
    send={(typed) => createFolder(ports.calls, typed, open?.id)}
    onDone={created}
    onClose={() => (creating = false)}
  />
{/if}

<style>
  .area {
    display: flex;
    gap: var(--space-24);
    min-inline-size: 0;
  }

  .area[data-stacked] {
    flex-direction: column;
  }

  .area[data-stacked] > :global(:first-child) {
    inline-size: auto;
  }

  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .toolbar {
    display: flex;
  }

  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
