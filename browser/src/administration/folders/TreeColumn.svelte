<!--
  The start column of Folders (NAV-18.1, NAV-18.2, NAV-18.5): the Tree `folders.tree`, the open
  folder selected and its ancestors expanded; while it is read, skeleton rows; when the read
  fails, the Error state with "Retry" in its place. At its end, once the tree is
  there, so that it does not move when it comes (UXQ-1.2), the Link `screen.trash` to the Trash bin, for a person whose capabilities hold `delete`.
-->
<script lang="ts">
  import { ErrorState, Link, Tree, catalogInUse, textIn } from "../../base_components";
  import type { Identifier } from "../../contracts";
  import type { FolderDocument } from "../../server_client/calls/index";
  import type { TreeState } from "./listing.svelte";
  import { nothingToDo } from "./items";
  import { ancestorsOf, treeNodesOf, whenChosen } from "./tree";

  /** The skeleton rows of a tree being read. */
  const SKELETON_ROWS = [0, 1, 2];

  /** The properties of the start column. */
  interface Properties {
    /** The tree, read or not. */
    tree: TreeState;
    /** The open folder; none at the top. */
    folder: Identifier | undefined;
    /** The address of the Trash bin, when its Link is drawn at the end of the column. */
    trash: string | undefined;
    /** What is done when a folder is chosen. */
    onChoose: (folder: FolderDocument) => void;
    /** What "Retry" does. */
    onRetry: () => void;
  }

  const properties: Properties = $props();

  /** What opening a level of the Tree asks: nothing, since every level is read. */
  const LEVELS_READ = { onOpen: nothingToDo } as const;

  const catalog = catalogInUse();
</script>

<div class="column">
  {#if properties.tree.kind === "read"}
    {@const tree = properties.tree.tree}
    <Tree
      label="folders.tree"
      nodes={treeNodesOf(tree)}
      selected={properties.folder?.text}
      expandedItems={ancestorsOf(tree, properties.folder)}
      onChoose={(id) => whenChosen(tree, id, properties.onChoose)}
      {...LEVELS_READ}
    />
  {:else if properties.tree.kind === "loading"}
    <div class="loading" aria-busy="true">
      <span class="ceyx-label">{textIn(catalog, "folders.tree")}</span>
      {#each SKELETON_ROWS as row (row)}
        <span class="ceyx-skeleton line"></span>
      {/each}
    </div>
  {:else}
    <ErrorState
      cause={properties.tree.failure.cause}
      requestId={properties.tree.failure.requestId}
      onRetry={properties.onRetry}
    />
  {/if}
  {#if properties.trash !== undefined && properties.tree.kind !== "loading"}
    <Link text="screen.trash" href={properties.trash} icon="trash" place="list" />
  {/if}
</div>

<style>
  .column {
    position: sticky;
    inset-block-start: calc(var(--row-comfortable) + var(--space-24));
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-8);
    box-sizing: border-box;
    inline-size: calc(var(--frame-bar-expanded) - var(--space-24));
    max-block-size: calc(100dvh - var(--row-comfortable) - var(--space-48));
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
