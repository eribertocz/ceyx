<!--
  List with columns (DSG-10.3): items with several properties to compare and sort (Folders, Trash
  bin, Administration). A `table` named by its label, with `aria-rowcount`, each row with
  `aria-rowindex`; a header that sorts is a `button` inside a `columnheader` with `aria-sort`, which
  Enter or Space presses; Tab reaches the controls of a row, and the page scrolls the rows. Only the
  rows in view, and a margin, are drawn (`RowWindow`, `@tanstack/virtual-core`); the counts stay
  true. A row may start with the square of its kind (DSG-12.4), under which the header leaves the
  same room, so that a header and its cells start at one pixel (DSG-11.3); its controls stand at its
  end, on one axis (DSG-11.2). In a list that is a tree each row has its level as an indent, which
  the screen says after the name (NAV-21.10). Its states: hover and focus inside a row (`surface-sunken` behind it),
  selected (`selection` behind it, a check mark, `aria-current`), loading (a skeleton of its rows,
  `aria-busy`), empty (the state Empty, DSG-6.3). Its rows move as UXQ-5.1 says.
-->
<script lang="ts" generics="Item, Column extends string">
  import { untrack, type Snippet } from "svelte";

  import { Icon, type IconName } from "../icons";
  import { ariaSortOf, nextSort, type Sort } from "./catalog/sort";
  import { Arriving, afterMovement } from "./after_paint.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { ListMovement } from "./movement";
  import { RowWindow } from "./rows.svelte";
  import type { StandingOut } from "./standing_out";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** How much of the width a column takes, beside the others. */
  type ColumnWidth = "wide" | "normal" | "narrow";

  /** A column of the list. */
  interface ListColumn {
    /** What tells it from the others. */
    readonly key: Column;
    /** Its header. */
    readonly header: Text;
    /** Whether the list can be sorted by it. */
    readonly sortable?: boolean;
    /** How much of the width it takes; `normal` when not given. */
    readonly width?: ColumnWidth;
    /** Whether it holds a number or a size, aligned at the end (DSG-11.3). */
    readonly isNumber?: boolean;
    /** Whether it starts with a date or another figure, aligned at the start, of one width (DSG-4.3). */
    readonly hasFigures?: boolean;
  }

  /** The state Empty of the list: why there is nothing, and its one action when it has one. */
  interface Empty {
    /** Why there is nothing. */
    readonly cause: Text;
    /** The icon of what is missing. */
    readonly icon?: IconName;
    /** The text of its one action. */
    readonly action?: Text;
    /** What the action does. */
    readonly onAction?: () => void;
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
    /** What a row starts with: the square of its kind or the initials of a person. */
    lead?: Snippet<[Item]> | undefined;
    /** The controls of a row, at its end. */
    acts?: Snippet<[Item]> | undefined;
    /** The room of those controls: one icon, or one Button with its text. */
    actsRoom?: "icon" | "button";
    /** The depth of an item in a tree, from 1; none in a list that is no tree. */
    levelOf?: ((item: Item) => number) | undefined;
    /** The column the list is sorted by, if any. */
    sort?: Sort<Column> | undefined;
    /** What is done when a header that sorts is pressed, with the new sort. */
    onSort?: (sort: Sort<Column>) => void;
    /** The keys of the items chosen. */
    selected?: readonly string[];
    /** The items that stand out for a while, if any. */
    standingOut?: StandingOut | undefined;
    /** Whether a row chosen starts with a check mark: not when its cell holds a Checkbox. */
    marksChosen?: boolean;
    /** Whether the items are being read. */
    loading?: boolean;
    /** How many lines the tallest row has: a name and what stands under it (DSG-11.2). */
    lines?: number;
    /** The state Empty, drawn when there is no item; none when the screen draws its own. */
    empty?: Empty | undefined;
    /** Whether it is a panel of its own, or stands inside a card. */
    look?: "panel" | "inside";
    /** Told which items are in view, whenever that changes. */
    onView?: ((items: readonly Item[]) => void) | undefined;
  }

  const {
    label,
    columns,
    items,
    keyOf,
    total,
    cell,
    lead,
    acts,
    actsRoom = "icon",
    levelOf,
    sort,
    onSort,
    selected = [],
    standingOut,
    marksChosen = true,
    loading = false,
    lines = 2,
    empty,
    look = "panel",
    onView,
  }: Properties = $props();

  /** The rows of the skeleton. */
  const SKELETON_ROWS = [0, 1, 2, 3, 4];

  /** The part of the width of each kind of column. */
  const WIDTHS: Readonly<Record<ColumnWidth, string>> = {
    wide: "minmax(calc(var(--space-48) * 3), 2fr)",
    normal: "minmax(calc(var(--space-48) + var(--space-32) + var(--space-8)), 1fr)",
    narrow: "minmax(calc(var(--space-48) + var(--space-32) + var(--space-8)), 0.7fr)",
  };

  const catalog = catalogInUse();
  const rowWindow = new RowWindow();
  const movement = new ListMovement();
  const arriving = new Arriving(() => rowWindow.isDrawn);
  let rows: HTMLElement | null = $state(null);
  let sample: HTMLElement | null = $state(null);
  let place: HTMLElement | null = $state(null);
  /** Whether the skeleton is drawn: under the window it stays until a movement ends (UXQ-5.3). */
  let isWaiting = $state(untrack(() => loading));
  const template = $derived(columns.map((column) => WIDTHS[column.width ?? "normal"]).join(" "));

  $effect(() => {
    const [body, row] = [rows, sample];
    if (body === null || row === null) {
      return undefined;
    }
    return untrack(() => rowWindow.attach(body, row, items.length));
  });

  /** The last item of the list as it was, and its place in it. */
  let last: { readonly index: number; readonly key: string } | undefined;

  /** Whether the list only got longer at its end: the item that was its last is where it was. */
  function isLonger(): boolean {
    const item = last === undefined ? undefined : items[last.index];
    return item !== undefined && last?.index !== items.length - 1 && keyOf(item) === last?.key;
  }

  $effect.pre(() => {
    void items;
    untrack(() => {
      movement.keep(rows);
      rowWindow.resize(items.length, isLonger());
      const item = items.at(-1);
      last = item === undefined ? undefined : { index: items.length - 1, key: keyOf(item) };
    });
  });

  $effect(() => {
    const { added } = rowWindow;
    if (added !== undefined) {
      untrack(() => {
        movement.enter(rows, new Set(items.slice(added.first, added.last + 1).map(keyOf)));
      });
    }
  });

  $effect(() => {
    void items;
    untrack(() => {
      movement.move(rows);
    });
  });

  $effect(() => {
    const sought = standingOut?.sought;
    if (sought !== undefined) {
      untrack(() => {
        rowWindow.reveal(items.findIndex((item) => keyOf(item) === sought));
      });
    }
  });

  $effect(() => {
    const view = rowWindow.inView;
    if (view !== undefined && onView !== undefined) {
      onView(items.slice(view.first, view.last + 1));
    }
  });

  /** Whether it came where nobody sees it: then it does not come in. */
  let isUnseen = $state(false);

  /** Whether the list is under the window, where nobody sees it yet. */
  function isUnderWindow(): boolean {
    return place !== null && place.getBoundingClientRect().top > innerHeight;
  }

  $effect.pre(() => {
    if (loading) {
      isWaiting = true;
      return undefined;
    }
    const draw = (): void => {
      isWaiting = false;
    };
    isUnseen = untrack(isUnderWindow);
    if (untrack(() => isUnseen)) {
      return afterMovement(draw);
    }
    draw();
    return undefined;
  });

  /** What tells the row drawn at `index` from the others. */
  function keyAt(index: number): string {
    const item = items[index];
    return item === undefined ? `gone ${String(index)}` : keyOf(item);
  }
</script>

{#if !isWaiting && items.length === 0 && empty !== undefined}
  {#if empty.icon === undefined && empty.action !== undefined && empty.onAction !== undefined}
    <EmptyState cause={empty.cause} action={empty.action} onAction={empty.onAction} />
  {:else}
    <EmptyState
      place="list"
      icon={empty.icon ?? "search"}
      cause={empty.cause}
      {...empty.action === undefined || empty.onAction === undefined
        ? {}
        : { action: empty.action, onAction: empty.onAction }}
    />
  {/if}
{:else}
  <div
    class={look === "panel" ? "ceyx-list ceyx-panel" : "ceyx-list"}
    data-look={look}
    data-component="list-with-columns"
    data-lead={lead === undefined ? undefined : ""}
    data-acts={acts === undefined ? undefined : actsRoom}
    style:--template={template}
    style:--lines={lines}
    role="table"
    aria-label={textIn(catalog, label)}
    aria-rowcount={total ?? items.length}
    aria-busy={isWaiting ? "true" : undefined}
    bind:this={place}
  >
    <div role="rowgroup" class="head" data-sticks class:alone={columns.length === 1}>
      <div role="row" class="row">
        {#each columns as column (column.key)}
          <div
            role="columnheader"
            class="cell ceyx-label"
            class:number={column.isNumber === true}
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
              {textIn(catalog, column.header)}
            {/if}
          </div>
        {/each}
      </div>
    </div>
    <span class="sample" aria-hidden="true" bind:this={sample}></span>
    {#if isWaiting}
      <div role="rowgroup">
        {#each SKELETON_ROWS as index (index)}
          <div role="row" class="row waiting" aria-hidden="true">
            {#each columns as column, place (column.key)}
              <span class="cell">
                {#if place === 0 && lead !== undefined}
                  <span class="ceyx-skeleton square" data-shape="panel"></span>
                {/if}
                <span class="ceyx-skeleton line"></span>
              </span>
            {/each}
          </div>
        {/each}
      </div>
    {:else}
      <div
        role="rowgroup"
        class={isUnseen ? "rows" : "rows ceyx-arrives"}
        data-drawing={rowWindow.isDrawn ? undefined : ""}
        data-arriving={arriving.isLayer ? "" : undefined}
        style:padding-block-start={`${String(rowWindow.room.before)}px`}
        style:padding-block-end={`${String(rowWindow.room.after)}px`}
        bind:this={rows}
      >
        {#each rowWindow.drawn as drawn (keyAt(drawn.index))}
          {@const item = items[drawn.index]}
          {#if item !== undefined}
            {@const chosen = selected.includes(keyOf(item))}
            {@const level = levelOf?.(item)}
            <div
              role="row"
              class={standingOut?.holds(keyOf(item)) === true ? "row item ceyx-tints" : "row item"}
              data-tinted={standingOut?.isTinted === true ? "" : undefined}
              data-key={keyOf(item)}
              aria-rowindex={drawn.index + 1}
              aria-current={chosen ? "true" : undefined}
            >
              {#each columns as column, index (column.key)}
                <div
                  role="cell"
                  class="cell"
                  class:number={column.isNumber === true}
                  class:figures={column.hasFigures === true}
                  style:--level={index === 0 && level !== undefined ? level : undefined}
                >
                  {#if index === 0 && lead !== undefined}{@render lead(item)}{/if}
                  {#if index === 0 && chosen && marksChosen}<Icon name="check" />{/if}
                  {@render cell(item, column.key)}
                </div>
              {/each}
              {#if acts !== undefined}
                <div role="cell" class="acts">
                  {@render acts(item)}
                </div>
              {/if}
            </div>
          {/if}
        {/each}
      </div>
    {/if}
  </div>
{/if}
