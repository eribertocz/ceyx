<!--
  The start column of Folders (NAV-18.1, NAV-18.2, NAV-18.5): the Tree `folders.tree` of the folders
  known so far, the open folder selected and its ancestors expanded; while none is, skeleton rows; a
  level opened before its folders are known asks for them; when a read fails, the Error state with
  "Retry" in its place. At its end, once every folder is there, so that it does not move when they
  come (UXQ-1.2), the Link `screen.trash` to the Trash bin, for a person whose capabilities hold
  `delete`.
-->
<script lang="ts">
  import { ErrorState, Link, Tree, catalogInUse, textIn } from "../../base_components";
  import type { Identifier } from "../../contracts";
  import type { FolderDocument } from "../../server_client/calls/index";
  import type { ShownFailure } from "./failure";
  import { ancestorsOf, treeNodesOf, whenChosen, type FolderTree } from "./tree";

  /** The skeleton rows of a tree being read. */
  const SKELETON_ROWS = [0, 1, 2];

  /** The properties of the start column. */
  interface Properties {
    /** The folders to draw; none while what comes first is not known. */
    tree: FolderTree | undefined;
    /** What the Error state shows, once a read failed. */
    failure: ShownFailure | undefined;
    /** The open folder; none at the top. */
    folder: Identifier | undefined;
    /** The address of the Trash bin, when its Link is drawn at the end of the column. */
    trash: string | undefined;
    /** What is done when a folder is chosen. */
    onChoose: (folder: FolderDocument) => void;
    /** Asks for the folders directly in `folder`, whose level opens. */
    onOpen: (folder: Identifier) => void;
    /** What "Retry" does. */
    onRetry: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const tree = $derived(properties.tree);
</script>

<div class="column" data-sticks="whole">
  {#if properties.failure !== undefined}
    <ErrorState
      cause={properties.failure.cause}
      requestId={properties.failure.requestId}
      onRetry={properties.onRetry}
    />
  {:else if tree !== undefined}
    <Tree
      label="folders.tree"
      nodes={treeNodesOf(tree)}
      selected={properties.folder?.text}
      expandedItems={ancestorsOf(tree, properties.folder)}
      onChoose={(id) => whenChosen(tree, id, properties.onChoose)}
      onOpen={(id) => whenChosen(tree, id, (folder) => properties.onOpen(folder.id))}
    />
  {:else}
    <div class="loading" aria-busy="true">
      <span class="ceyx-label">{textIn(catalog, "folders.tree")}</span>
      {#each SKELETON_ROWS as row (row)}
        <span class="ceyx-skeleton line"></span>
      {/each}
    </div>
  {/if}
  {#if properties.trash !== undefined && (tree?.isWhole === true || properties.failure !== undefined)}
    <Link text="screen.trash" href={properties.trash} icon="trash" place="list" />
  {/if}
</div>

<style>
  .column {
    position: sticky;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-8);
    box-sizing: border-box;
    inline-size: calc(var(--frame-bar-expanded) - var(--space-24));
    overflow-y: auto;
    scrollbar-width: thin;
  }

  .loading {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .line {
    block-size: var(--space-24);
  }
</style>
