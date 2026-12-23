<!--
  Move (NAV-19.5, NAV-19.7): the Tree of the folders the item may go to, the line
  `dialog.move.not_allowed` when the folder chosen cannot take it, what the move would change once
  checked, and the Primary Button `dialog.move.check`, then `dialog.move.confirm`.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { Dialog, Tree, catalogInUse, textIn } from "../../base_components";
  import type { AccessPreviewDocument, FolderDocument } from "../../server_client/calls/index";
  import { move, tryMove } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import { LEVEL_TEXTS } from "./grants";
  import { nameOf, nothingToDo, type LibraryItem } from "./items";
  import { leftOutOfMove, mayMoveInto, previewNameOf, type MoveStep } from "./move";
  import type { FolderPorts } from "./ports";
  import PreviewLists from "./PreviewLists.svelte";
  import { sayPreview, shownPreview } from "./preview";
  import { ActRun } from "./run.svelte";
  import { ancestorsOf, treeNodesOf, type FolderTree } from "./tree";

  /** The properties of the dialog of a move. */
  interface Properties {
    /** The item. */
    item: LibraryItem;
    /** The tree of folders. */
    tree: FolderTree;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** Reads the item again after a refusal because it changed, in the place of `item`. */
    readAgain: () => Promise<void>;
    /** What is done once moved, with the item after it and the name of its new folder. */
    onDone: (item: LibraryItem, folder: string) => void;
    /** What is done when it closes without moving. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  /** What opening a level of the Tree asks: nothing, since every level is read. */
  const LEVELS_READ = { onOpen: nothingToDo } as const;

  const catalog = catalogInUse();
  let chosen: string | undefined = $state();
  let step: MoveStep = $state("check");
  let preview: AccessPreviewDocument | undefined = $state();
  const run = new ActRun(
    [],
    untrack(() => properties.readAgain),
  );

  const nodes = $derived(
    treeNodesOf(properties.tree, leftOutOfMove(properties.tree, properties.item)),
  );
  const chosenFolder = $derived(
    chosen === undefined ? undefined : properties.tree.byId.get(chosen),
  );
  const allowed = $derived(mayMoveInto(properties.item, chosenFolder));
  const shown = $derived(
    preview === undefined
      ? undefined
      : shownPreview(preview, {
          nameOf: previewNameOf(properties.tree, properties.item),
          levelName: (level) => textIn(catalog, LEVEL_TEXTS[level]),
          formats: properties.ports.formats,
        }),
  );

  /** Chooses `id`, going back to the check. */
  function choose(id: string): void {
    chosen = id;
    step = "check";
    preview = undefined;
    run.clear();
  }

  /** The folder chosen, when the item may move into it. */
  const target = $derived(allowed ? chosenFolder : undefined);

  /** Checks the move, then, once checked, sends it. */
  async function act(): Promise<void> {
    if (step === "check") {
      preview = await run.sendWith(target, (folder) =>
        tryMove(properties.ports.calls, properties.item, folder.id),
      );
      if (preview !== undefined) {
        step = "confirm";
      }
      if (shown !== undefined) {
        sayPreview(shown, properties.ports.voice.say);
      }
      return;
    }
    const done = await run.sendWith(target, (folder) => movedInto(folder));
    if (done !== undefined) {
      properties.onDone(done.item, done.folder);
    }
  }

  /** Moves the item into `folder`: the item after it, with the name of the folder. */
  async function movedInto(folder: FolderDocument) {
    const called = await move(properties.ports.calls, properties.item, folder.id);
    return called.kind === "document"
      ? { kind: "document" as const, value: { item: called.value, folder: folder.name } }
      : called;
  }
</script>

<Dialog
  title={{ key: "dialog.move.title", arguments: { name: nameOf(properties.item) } }}
  open={true}
  onClose={properties.onClose}
>
  <Tree
    label="folders.tree"
    {nodes}
    selected={chosen}
    expandedItems={ancestorsOf(properties.tree, chosenFolder?.id)}
    onChoose={choose}
    {...LEVELS_READ}
  />
  {#if chosen !== undefined && !allowed}
    <p class="line">{textIn(catalog, "dialog.move.not_allowed")}</p>
  {/if}
  {#if shown !== undefined && step === "confirm"}
    <PreviewLists preview={shown} />
  {/if}
  <DialogButtons
    act={step === "check" ? "dialog.move.check" : "dialog.move.confirm"}
    enabled={target !== undefined}
    sending={run.sending}
    refusal={run.atTop}
    onAct={() => void act()}
    onCancel={properties.onClose}
  />
</Dialog>

<style>
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>
