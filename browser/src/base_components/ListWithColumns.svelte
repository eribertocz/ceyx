<!--
  List with columns (DSG-10.3): items with several properties to compare and sort (Folders, Trash
  bin, Administration). A `table` named by its label, with `aria-rowcount`, each row with
  `aria-rowindex`; a header that sorts is a `button` inside a `columnheader` with `aria-sort`, which
  Enter or Space presses; Tab reaches the rows, which the arrow keys scroll, and the controls of a
  row. Only the rows in view, and a margin,
  are drawn (`RowWindow`, `@tanstack/virtual-core`); the counts stay true. Its states: hover and
  focus inside a row (`surface-sunken` behind it), selected (`selection` behind it, a check mark,
  `aria-current`), loading (a skeleton of its rows, `aria-busy`), empty (the state Empty, DSG-6.3).
-->
<script lang="ts" generics="Item, Column extends string">
  import { untrack, type Snippet } from "svelte";

  import { Icon } from "../icons";
  import { ariaSortOf, nextSort, type Sort } from "./catalog/sort";
  import EmptyState from "./EmptyState.svelte";
  import { RowWindow } from "./rows.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** A column of the list. */
  interface ListColumn {
    /** What tells it from the others. */
    readonly key: Column;
    /** Its header. */
    readonly header: Text;
    /** Whether the list can be sorted by it. */
    readonly sortable?: boolean;
  }

  /** The state Empty of the list: why there is nothing, and its one action. */
  interface Empty {
    /** Why there is nothing. */
    readonly cause: Text;
    /** The text of its one action. */
    readonly action: Text;
    /** What the action does. */
    readonly onAction: () => void;
  }

  /** The properties of a list with columns. */
  interface Properties {
    /** The label of the list, which is its name. */
    label: Text;
    /** The columns, in their order. */
    columns: readonly ListColumn[];
    /** The items read, in the order of the list. */
    items: readonly Item[];
    /** What tells an item from the others. */
    keyOf: (item: Item) => string;
    /** How many items the list has, read or not; the items read when not given. */
    total?: number | undefined;
    /** The cell of an item in a column. */
    cell: Snippet<[Item, Column]>;
    /** The column the list is sorted by, if any. */
    sort?: Sort<Column> | undefined;
    /** What is done when a header that sorts is pressed, with the new sort. */
    onSort?: (sort: Sort<Column>) => void;
    /** The keys of the items chosen. */
    selected?: readonly string[];
    /** Whether the items are being read. */
    loading?: boolean;
    /** The state Empty, drawn when there is no item. */
    empty: Empty;
    /** How many rows are in view at most. */
    rowsInView?: number;
  }

  const {
    label,
    columns,
    items,
    keyOf,
    total,
    cell,
    sort,
    onSort,
    selected = [],
    loading = false,
    empty,
    rowsInView = 10,
  }: Properties = $props();

  const catalog = catalogInUse();
  const rowWindow = new RowWindow();
  let body: HTMLElement | undefined = $state();
  const skeletonRows = $derived(
    Array.from({ length: Math.min(rowsInView, 3) }, (_, index) => index),
  );

  $effect(() => {
    const element = body;
    if (element === undefined) {
      return undefined;
    }
    return untrack(() => rowWindow.attach(element, items.length, rowsInView));
  });

  $effect(() => {
    rowWindow.resize(items.length);
  });
</script>

<div
  class="ceyx-list"
  data-component="list-with-columns"
  style:--columns={columns.length}
  style:--rows-in-view={Math.max(1, Math.min(rowsInView, items.length))}
>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (a region that scrolls is reached by keyboard, ENG-3.16) -->
  <div class="scroller" tabindex={items.length > rowsInView ? 0 : undefined} bind:this={body}>
    <div
      role="table"
      aria-label={textIn(catalog, label)}
      aria-rowcount={total ?? items.length}
      aria-busy={loading ? "true" : undefined}
    >
      <div role="rowgroup" class="head">
        <div role="row" class="row">
          {#each columns as column (column.key)}
            <div
              role="columnheader"
              aria-sort={column.sortable === true ? ariaSortOf(sort, column.key) : undefined}
            >
              {#if column.sortable === true}
                <button
                  type="button"
                  class="sorter"
                  onclick={() => onSort?.(nextSort(sort, column.key))}
                >
                  {textIn(catalog, column.header)}
                </button>
              {:else}
                <span class="header">{textIn(catalog, column.header)}</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>
      {#if loading}
        <div role="rowgroup">
          {#each skeletonRows as index (index)}
            <div role="row" class="row" aria-hidden="true">
              {#each columns as column (column.key)}
                <span class="skeleton"></span>
              {/each}
            </div>
          {/each}
        </div>
      {:else if items.length > 0}
        <div
          role="rowgroup"
          style:padding-block-start={`${String(rowWindow.room.before)}px`}
          style:padding-block-end={`${String(rowWindow.room.after)}px`}
        >
          {#each rowWindow.drawn as drawn (drawn.index)}
            {@const item = items[drawn.index]}
            {#if item !== undefined}
              {@const chosen = selected.includes(keyOf(item))}
              <div
                role="row"
                class="row item"
                aria-rowindex={drawn.index + 1}
                aria-current={chosen ? "true" : undefined}
              >
                {#each columns as column, index (column.key)}
                  <div role="cell" class="cell">
                    {#if index === 0 && chosen}<Icon name="check" />{/if}
                    {@render cell(item, column.key)}
                  </div>
                {/each}
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  </div>
  {#if !loading && items.length === 0}
    <EmptyState cause={empty.cause} action={empty.action} onAction={empty.onAction} />
  {/if}
</div>

<style>
  .ceyx-list {
    --columns: 1;
    --rows-in-view: 10;
    display: flex;
    flex-direction: column;
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .row {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    align-items: center;
    gap: var(--space-8);
    box-sizing: border-box;
    block-size: var(--row);
    padding-inline: var(--space-12);
  }

  .head {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--layer-0);
    background-color: var(--color-surface);
  }

  .head .row {
    border-block-end: var(--stroke-1) solid var(--color-border);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .scroller {
    max-block-size: calc(var(--row) * (var(--rows-in-view) + 1));
    overflow-y: auto;
  }

  .scroller:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: calc(var(--stroke-focus) * -1);
  }

  .item:hover,
  .item:focus-within {
    background-color: var(--color-surface-sunken);
  }

  .item[aria-current="true"],
  .item[aria-current="true"]:hover {
    background-color: var(--color-selection);
  }

  .cell {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .sorter {
    display: inline-flex;
    align-items: center;
    box-sizing: border-box;
    min-block-size: var(--space-24);
    margin: 0;
    padding-inline: var(--space-4);
    border: 0;
    border-radius: var(--radius-control);
    background-color: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .sorter:hover {
    background-color: var(--color-surface-sunken);
  }

  .sorter:focus-visible {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  .header {
    padding-inline: var(--space-4);
  }

  .skeleton {
    block-size: var(--icon-16);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  :global([data-theme^="high-contrast"]) .item[aria-current="true"] {
    outline: var(--stroke-2) solid var(--color-action);
    outline-offset: calc(var(--stroke-2) * -1);
  }

  @media (forced-colors: active) {
    .item[aria-current="true"],
    .item[aria-current="true"]:hover {
      outline: var(--stroke-2) solid Highlight;
      outline-offset: calc(var(--stroke-2) * -1);
      background-color: Canvas;
      color: CanvasText;
    }

    .skeleton {
      background-color: GrayText;
    }
  }
</style>
