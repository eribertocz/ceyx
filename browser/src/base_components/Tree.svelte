<!--
  Tree (DSG-10.3): a hierarchy opened level by level (the folders); the children of an item are
  read when it opens. A `tree` of `treeitem`, each with `aria-level` and, when it has children,
  `aria-expanded`, named by its label. Arrow up and down move; Right opens, or moves to the first
  child; Left closes, or moves to the parent; Home, End; a letter jumps; Enter chooses. One item
  takes the focus at a time. A closed branch shows `chevron-right`, an open one `chevron-down`
  (DSG-10.7). Its states: hover (`surface-sunken` behind it), focus (the ring of DSG-5.5),
  selected (`selection` behind it, a check mark, `aria-selected`), expanded, and loading (a
  skeleton of a row under the item whose children are being read, which is `aria-busy`). The
  screen may name items to open, such as the ancestors of the folder chosen (NAV-18.1).
-->
<script lang="ts">
  import { tick, untrack } from "svelte";

  import { Icon, type IconName } from "../icons";
  import { treeAct, treeRows, withExpanded, type TreeAct, type TreeNode } from "./catalog/tree";
  import { catalogInUse, shownIn, textIn, type Shown, type Text } from "./texts";

  /** The name of an item, and the icon before it, if any. */
  interface ItemName {
    /** What the item is called. */
    readonly text: Shown;
    /** An icon that says what kind of item it is. */
    readonly icon?: IconName;
  }

  /** The properties of a tree. */
  interface Properties {
    /** The label of the tree, which is its name. */
    label: Text;
    /** The items of the first level. */
    nodes: readonly TreeNode<ItemName>[];
    /** The item chosen, if any. */
    selected?: string | undefined;
    /** What is done when an item is chosen. */
    onChoose: (id: string) => void;
    /** What is done when an item whose children are not read opens: the screen reads them. */
    onOpen: (id: string) => void;
    /** Items opened when the tree is drawn and whenever this changes; others stay as they are. */
    expandedItems?: readonly string[];
  }

  const { label, nodes, selected, onChoose, onOpen, expandedItems = [] }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let expanded = $state<ReadonlySet<string>>(new Set());
  let focusedId = $state<string | undefined>(undefined);
  let list: HTMLElement | undefined = $state();

  const rows = $derived(treeRows(nodes, expanded));

  $effect.pre(() => {
    const named = expandedItems;
    expanded = withExpanded(
      untrack(() => expanded),
      named,
    );
  });
  const focusable = $derived(focusedId ?? selected ?? nodes[0]?.id);

  function nameOf(name: ItemName): string {
    return shownIn(catalog, name.text);
  }

  function open(node: TreeNode<ItemName>): void {
    expanded = new Set([...expanded, node.id]);
    if (node.children === undefined) {
      onOpen(node.id);
    }
  }

  function close(itemId: string): void {
    expanded = new Set([...expanded].filter((open) => open !== itemId));
  }

  async function focusItem(itemId: string): Promise<void> {
    focusedId = itemId;
    await tick();
    list?.querySelector<HTMLElement>(`[data-item="${CSS.escape(itemId)}"]`)?.focus();
  }

  function nodeOf(itemId: string): TreeNode<ItemName> | undefined {
    const row = rows.find((shown) => shown.kind === "item" && shown.node.id === itemId);
    return row?.kind === "item" ? row.node : undefined;
  }

  function act(action: TreeAct): void {
    if (action === undefined) {
      return;
    }
    const node = nodeOf(action.id);
    if (action.kind === "open" && node !== undefined) {
      open(node);
    } else if (action.kind === "close") {
      close(action.id);
    } else if (action.kind === "choose") {
      onChoose(action.id);
    } else {
      void focusItem(action.id);
    }
  }

  function onKeyDown(event: KeyboardEvent, itemId: string): void {
    if (event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    const action = treeAct(rows, itemId, event.key, nameOf);
    if (action !== undefined) {
      event.preventDefault();
      act(action);
    }
  }

  function onPress(node: TreeNode<ItemName>): void {
    void focusItem(node.id);
    onChoose(node.id);
  }

  function onToggle(event: MouseEvent, node: TreeNode<ItemName>, isOpen: boolean): void {
    event.stopPropagation();
    if (isOpen) {
      close(node.id);
    } else {
      open(node);
    }
    void focusItem(node.id);
  }
</script>

<div class="ceyx-tree" data-component="tree">
  <span class="label" id={`${id}-label`}>{textIn(catalog, label)}</span>
  <ul role="tree" aria-labelledby={`${id}-label`} bind:this={list}>
    {#each rows as row (row.kind === "item" ? row.node.id : `${row.parent} loading`)}
      {#if row.kind === "item"}
        <li
          role="treeitem"
          class="item"
          style:--level={row.level}
          data-item={row.node.id}
          aria-level={row.level}
          aria-expanded={row.node.hasChildren ? row.expanded : undefined}
          aria-selected={row.node.id === selected}
          aria-busy={row.expanded && row.node.children === undefined ? "true" : undefined}
          tabindex={row.node.id === focusable ? 0 : -1}
          onclick={() => {
            onPress(row.node);
          }}
          onkeydown={(event) => {
            onKeyDown(event, row.node.id);
          }}
        >
          {#if row.node.hasChildren}
            <span
              class="toggle"
              aria-hidden="true"
              onclick={(event) => {
                onToggle(event, row.node, row.expanded);
              }}
            >
              <Icon name={row.expanded ? "chevron-down" : "chevron-right"} />
            </span>
          {:else}
            <span class="toggle"></span>
          {/if}
          {#if row.node.name.icon !== undefined}
            <Icon name={row.node.name.icon} />
          {/if}
          <span class="name">{nameOf(row.node.name)}</span>
          {#if row.node.id === selected}
            <Icon name="check" />
          {/if}
        </li>
      {:else}
        <li class="item loading" role="none" aria-hidden="true" style:--level={row.level}>
          <span class="skeleton"></span>
        </li>
      {/if}
    {/each}
  </ul>
</div>

<style>
  .ceyx-tree {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .label {
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-4);
    list-style: none;
  }

  .item {
    --level: 1;
    display: flex;
    align-items: center;
    gap: var(--space-8);
    box-sizing: border-box;
    min-block-size: var(--row);
    padding-inline-start: calc(var(--space-24) * (var(--level) - 1) + var(--space-4));
    padding-inline-end: var(--space-12);
    border-radius: var(--radius-control);
    cursor: pointer;
  }

  .item:hover:not(.loading) {
    background-color: var(--color-surface-sunken);
  }

  .item:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  .item[aria-selected="true"],
  .item[aria-selected="true"]:hover {
    background-color: var(--color-selection);
  }

  .toggle {
    display: inline-flex;
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
  }

  .name {
    flex: auto;
    min-inline-size: 0;
  }

  .skeleton {
    flex: auto;
    block-size: var(--icon-16);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  :global([data-theme^="high-contrast"]) .item[aria-selected="true"] {
    border: var(--stroke-2) solid var(--color-action);
  }

  @media (pointer: coarse) {
    .item {
      min-block-size: var(--row-comfortable);
    }
  }

  @media (forced-colors: active) {
    .item[aria-selected="true"],
    .item[aria-selected="true"]:hover {
      border: var(--stroke-2) solid Highlight;
      background-color: Canvas;
      color: CanvasText;
    }

    .skeleton {
      background-color: GrayText;
    }
  }
</style>
