<!--
  The dialog of an item that its menu opened (NAV-19): Rename, Tags, Move, Who can view, edit and
  manage, or Delete, each on the item as read, which a refusal because it changed reads again
  (NAV-19.1).
-->
<script lang="ts">
  import type { Identifier } from "../../contracts";
  import AccessDialog from "./AccessDialog.svelte";
  import { readAgain, rename } from "./acts";
  import type { DialogDone, OpenDialog } from "./actions.svelte";
  import DeleteDialog from "./DeleteDialog.svelte";
  import { nameOf, type LibraryItem } from "./items";
  import MoveDialog from "./MoveDialog.svelte";
  import NameDialog from "./NameDialog.svelte";
  import type { FolderPorts } from "./ports";
  import TagsDialog from "./TagsDialog.svelte";
  import type { FolderTree } from "./tree";

  /** The properties of the host of the dialogs. */
  interface Properties {
    /** The dialog open. */
    dialog: OpenDialog;
    /** The folders known; none while the dialog that needs them has nothing to show of them. */
    tree: FolderTree | undefined;
    /** Asks for the folders directly in a folder, whose level opens in the Tree of Move. */
    onOpenLevel?: ((folder: Identifier) => void) | undefined;
    /** What the dialogs are drawn with. */
    ports: FolderPorts;
    /** What is done once an act is done, which began with the item `before`. */
    onDone: (done: DialogDone, before: LibraryItem) => void;
    /** What is done when the dialog closes. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  let item: LibraryItem = $derived(properties.dialog.item);

  /** Reads the item again, keeping it when the read fails. */
  async function again(): Promise<void> {
    const called = await readAgain(properties.ports.calls, item);
    if (called.kind === "document") {
      item = called.value;
    }
  }

  /** The act of the dialog is `done`. */
  function finish(done: DialogDone): void {
    properties.onDone(done, properties.dialog.item);
  }
</script>

{#if properties.dialog.kind === "rename"}
  <NameDialog
    title={{ key: "dialog.rename.title", arguments: { name: nameOf(properties.dialog.item) } }}
    icon="pencil"
    act="dialog.rename.confirm"
    initial={nameOf(properties.dialog.item)}
    send={(name) => rename(properties.ports.calls, item, name)}
    readAgain={again}
    onDone={(done) => finish({ kind: "rename", item: done })}
    onClose={properties.onClose}
  />
{:else if properties.dialog.kind === "tags"}
  <TagsDialog
    {item}
    ports={properties.ports}
    readAgain={again}
    onDone={(done) => finish({ kind: "tags", item: done })}
    onClose={properties.onClose}
  />
{:else if properties.dialog.kind === "move" && properties.tree !== undefined}
  <MoveDialog
    {item}
    tree={properties.tree}
    ports={properties.ports}
    onOpenLevel={properties.onOpenLevel}
    readAgain={again}
    onDone={(done, folder) => finish({ kind: "move", item: done, folder })}
    onClose={properties.onClose}
  />
{:else if properties.dialog.kind === "access" && properties.tree !== undefined}
  <AccessDialog
    {item}
    tree={properties.tree}
    ports={properties.ports}
    readAgain={again}
    onDone={(done) => finish({ kind: "access", item: done })}
    onClose={properties.onClose}
  />
{:else if properties.dialog.kind === "delete"}
  <DeleteDialog
    {item}
    ports={properties.ports}
    readAgain={again}
    onDone={(done) => finish({ kind: "delete", item: done })}
    onClose={properties.onClose}
  />
{/if}
