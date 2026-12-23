<!--
  Delete (NAV-19.8): the text `dialog.delete.entry` or, for a folder, `dialog.delete.folder`, and
  the Primary Button `dialog.delete.confirm`, which sends `delete` or `delete_folder` (CON-17.7),
  drawn as what takes something away, with the first focus on Cancel (DSG-12.6).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { Dialog, catalogInUse, textIn } from "../../base_components";
  import { plainAct } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import { nameOf, type LibraryItem } from "./items";
  import type { FolderPorts } from "./ports";
  import { ActRun } from "./run.svelte";

  /** The properties of the dialog of a deletion. */
  interface Properties {
    /** The item. */
    item: LibraryItem;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** Reads the item again after a refusal because it changed, in the place of `item`. */
    readAgain: () => Promise<void>;
    /** What is done once it is in the trash bin, with the item after it. */
    onDone: (item: LibraryItem) => void;
    /** What is done when it closes without deleting. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const run = new ActRun(
    [],
    untrack(() => properties.readAgain),
  );

  /** Sends the deletion, once. */
  async function act(): Promise<void> {
    const done = await run.send(() => plainAct(properties.ports.calls, properties.item, "delete"));
    if (done !== undefined) {
      properties.onDone(done);
    }
  }
</script>

<Dialog
  title={{ key: "dialog.delete.title", arguments: { name: nameOf(properties.item) } }}
  icon="trash"
  removes={true}
  open={true}
  onClose={properties.onClose}
>
  <p class="ceyx-muted">
    {textIn(
      catalog,
      properties.item.kind === "folder" ? "dialog.delete.folder" : "dialog.delete.entry",
    )}
  </p>
  {#snippet buttons()}
    <DialogButtons
      removes={true}
      act="dialog.delete.confirm"
      enabled={true}
      sending={run.sending}
      refusal={run.atTop}
      onAct={() => void act()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>
