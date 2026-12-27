<!--
  Move (NAV-19.5, NAV-19.7): the Tree of the folders the item may go to, the line
  `dialog.move.not_allowed` when the folder chosen cannot take it, what the move would change, which
  is asked by itself after each choice (NAV-21.7), and the Primary Button `dialog.move.confirm`,
  disabled until the answer to exactly what is chosen is on screen.
-->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";

  import { Dialog, Tree, catalogInUse, textIn } from "../../base_components";
  import type { AccessPreviewDocument, FolderDocument } from "../../server_client/calls/index";
  import { move, tryMove } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import { LEVEL_TEXTS } from "./grants";
  import type { Identifier } from "../../contracts";
  import { nameOf, type LibraryItem } from "./items";
  import { leftOutOfMove, mayMoveInto, previewNameOf } from "./move";
  import type { FolderPorts } from "./ports";
  import PreviewLists from "./PreviewLists.svelte";
  import { sayPreview, shownPreview, type ShownPreview } from "./preview";
  import { ActRun } from "./run.svelte";
  import { TriedAct } from "./tried.svelte";
  import { ancestorsOf, treeNodesOf, whenChosen, type FolderTree } from "./tree";

  /** The properties of the dialog of a move. */
  interface Properties {
    /** The item. */
    item: LibraryItem;
    /** The folders known now. */
    tree: FolderTree;
    /** Asks for the folders directly in a folder, whose level opens; none when all are known. */
    onOpenLevel?: ((folder: Identifier) => void) | undefined;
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

  const catalog = catalogInUse();
  let chosen: string | undefined = $state();
  const run = new ActRun(
    [],
    untrack(() => properties.readAgain),
  );
  const tried = new TriedAct<AccessPreviewDocument>(
    [],
    untrack(() => properties.readAgain),
    (answer) => {
      sayPreview(previewOf(answer), properties.ports.voice.say);
    },
  );

  const nodes = $derived(
    treeNodesOf(properties.tree, leftOutOfMove(properties.tree, properties.item)),
  );
  const chosenFolder = $derived(
    chosen === undefined ? undefined : properties.tree.byId.get(chosen),
  );
  const allowed = $derived(mayMoveInto(properties.item, chosenFolder));
  const shown = $derived(tried.answer === undefined ? undefined : previewOf(tried.answer));

  /** What the dialog shows of `answer`. */
  function previewOf(answer: AccessPreviewDocument): ShownPreview {
    return shownPreview(answer, {
      nameOf: previewNameOf(properties.tree, properties.item),
      levelName: (level) => textIn(catalog, LEVEL_TEXTS[level]),
      formats: properties.ports.formats,
    });
  }

  /** Chooses `id`, and asks what moving the item there would change. */
  function choose(id: string): void {
    chosen = id;
    run.clear();
    ask();
  }

  /** Asks what moving the item into the folder chosen would change. */
  function ask(): void {
    const folder = target?.id;
    tried.choose(
      folder === undefined
        ? undefined
        : () => tryMove(properties.ports.calls, properties.item, folder),
    );
  }

  onDestroy(() => {
    tried.stop();
  });

  /** The folder chosen, when the item may move into it. */
  const target = $derived(allowed ? chosenFolder : undefined);

  /** Sends the move; refused because the item changed, what it would change is asked again. */
  async function act(): Promise<void> {
    const done = await run.sendWith(target, (folder) => movedInto(folder));
    if (done !== undefined) {
      properties.onDone(done.item, done.folder);
    } else if (run.refusal?.changed === true) {
      ask();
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
  icon="folder-input"
  open={true}
  onClose={properties.onClose}
>
  <Tree
    label="folders.tree"
    {nodes}
    selected={chosen}
    expandedItems={ancestorsOf(properties.tree, chosenFolder?.id)}
    onChoose={choose}
    onOpen={(id) =>
      whenChosen(properties.tree, id, (folder) => properties.onOpenLevel?.(folder.id))}
  />
  {#if chosen !== undefined && !allowed}
    <p class="ceyx-muted">{textIn(catalog, "dialog.move.not_allowed")}</p>
  {/if}
  {#if tried.isWaiting || shown !== undefined}
    <PreviewLists preview={shown} />
  {/if}
  {#snippet buttons()}
    <DialogButtons
      act="dialog.move.confirm"
      enabled={shown !== undefined}
      sending={run.sending}
      refusal={run.atTop ?? tried.refusal?.text}
      onAct={() => void act()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>
