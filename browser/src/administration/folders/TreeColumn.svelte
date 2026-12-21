<!--
  The start column of Folders (NAV-18.1, NAV-18.2, NAV-18.5): the Tree `folders.tree`, the open
  folder selected and its ancestors expanded; while it is read, skeleton rows; when the read
  fails, the Error state with "Retry" in its place. At its end, the Link `screen.trash` to the
  Trash bin, for a person whose capabilities hold `delete`.
-->
<script lang="ts">
  import { ErrorState, Link, Tree, catalogInUse, textIn } from "../../base_components";
  import type { Identifier } from "../../contracts";
  import type { FolderDocument } from "../../server_client/calls/index";
  import { Icon } from "../../icons";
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
      <span class="label">{textIn(catalog, "folders.tree")}</span>
      {#each SKELETON_ROWS as row (row)}
        <span class="skeleton"></span>
      {/each}
    </div>
  {:else}
    <ErrorState
      cause={properties.tree.failure.cause}
      requestId={properties.tree.failure.requestId}
      onRetry={properties.onRetry}
    />
  {/if}
  {#if properties.trash !== undefined}
    <span class="trash">
      <Icon name="trash" />
      <Link text="screen.trash" href={properties.trash} />
    </span>
  {/if}
</div>

<style>
  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    box-sizing: border-box;
    inline-size: var(--frame-bar-expanded);
    flex: none;
  }

  .loading {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .label {
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .skeleton {
    block-size: var(--space-24);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  .trash {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
  }

  @media (forced-colors: active) {
    .skeleton {
      background-color: GrayText;
    }
  }
</style>
