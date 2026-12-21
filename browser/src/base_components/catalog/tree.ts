/**
 * The logic of a Tree (DSG-10.3): a hierarchy opened level by level, whose children are read when
 * it opens. The rows in view are its items, each with its level and its parent, and, under an
 * open item whose children are not read yet, one row that is loading. The keys: Arrow up and
 * down move; Right opens, or moves to the first child; Left closes, or moves to the parent; Home,
 * End; a letter jumps; Enter chooses.
 */

/** An item of a tree. */
export interface TreeNode<Name> {
  /** What tells it from every other item of the tree. */
  readonly id: string;
  /** Its name. */
  readonly name: Name;
  /** Whether it has children, read or not. */
  readonly hasChildren: boolean;
  /** Its children, once they are read; none while they are not. */
  readonly children?: readonly TreeNode<Name>[] | undefined;
}

/** A row of a tree in view: an item, or the row of children being read. */
export type TreeRow<Name> =
  | {
      readonly kind: "item";
      readonly node: TreeNode<Name>;
      readonly level: number;
      readonly parent: string | undefined;
      readonly expanded: boolean;
    }
  | { readonly kind: "loading"; readonly level: number; readonly parent: string };

/** The rows in view of the items `nodes` at `level`, under `parent`, with `expanded` open. */
export function treeRows<Name>(
  nodes: readonly TreeNode<Name>[],
  expanded: ReadonlySet<string>,
  level = 1,
  parent: string | undefined = undefined,
): readonly TreeRow<Name>[] {
  return nodes.flatMap((node): TreeRow<Name>[] => {
    const open = node.hasChildren && expanded.has(node.id);
    const row: TreeRow<Name> = { kind: "item", node, level, parent, expanded: open };
    if (!open) {
      return [row];
    }
    if (node.children === undefined) {
      return [row, { kind: "loading", level: level + 1, parent: node.id }];
    }
    return [row, ...treeRows(node.children, expanded, level + 1, node.id)];
  });
}

/**
 * The items open once `named` are opened too: those already open stay open, so that naming the
 * ancestors of a folder never closes what the person opened (NAV-18.1).
 */
export function withExpanded(
  expanded: ReadonlySet<string>,
  named: readonly string[],
): ReadonlySet<string> {
  return named.every((id) => expanded.has(id)) ? expanded : new Set([...expanded, ...named]);
}

/** What a key does in a tree: move the focus, open, close or choose an item; or nothing. */
export type TreeAct =
  { readonly kind: "focus" | "open" | "close" | "choose"; readonly id: string } | undefined;

/** An item row of a tree in view. */
type ItemRow<Name> = Extract<TreeRow<Name>, { kind: "item" }>;

/** The item rows of `rows`, in their order. */
function itemRows<Name>(rows: readonly TreeRow<Name>[]): readonly ItemRow<Name>[] {
  return rows.filter((row): row is ItemRow<Name> => row.kind === "item");
}

/** Right: open a closed branch; on an open one, move to its first child once it is read. */
function rightAct<Name>(row: ItemRow<Name>): TreeAct {
  if (!row.node.hasChildren) {
    return undefined;
  }
  if (!row.expanded) {
    return { kind: "open", id: row.node.id };
  }
  const first = row.node.children?.[0];
  return first === undefined ? undefined : { kind: "focus", id: first.id };
}

/** Left: close an open branch; otherwise move to the parent. */
function leftAct<Name>(row: ItemRow<Name>): TreeAct {
  if (row.expanded) {
    return { kind: "close", id: row.node.id };
  }
  return row.parent === undefined ? undefined : { kind: "focus", id: row.parent };
}

/** The item after `index` whose name starts with `letter`, from the next one, around the end. */
function letterAct<Name>(
  items: readonly ItemRow<Name>[],
  index: number,
  letter: string,
  nameOf: (name: Name) => string,
): TreeAct {
  const wanted = letter.toLocaleLowerCase();
  const order = [...items.slice(index + 1), ...items.slice(0, index + 1)];
  const found = order.find((row) => nameOf(row.node.name).toLocaleLowerCase().startsWith(wanted));
  return found === undefined ? undefined : { kind: "focus", id: found.node.id };
}

/** Move the focus to the item at `index`, if there is one. */
function focusAt<Name>(items: readonly ItemRow<Name>[], index: number): TreeAct {
  const row = items[index];
  return row === undefined ? undefined : { kind: "focus", id: row.node.id };
}

/**
 * What `key` does in the tree of the rows `rows`, the item `focused` having the focus; `nameOf`
 * gives the text of a name, for a letter to jump to.
 */
export function treeAct<Name>(
  rows: readonly TreeRow<Name>[],
  focused: string,
  key: string,
  nameOf: (name: Name) => string,
): TreeAct {
  const items = itemRows(rows);
  const index = items.findIndex((row) => row.node.id === focused);
  const row = items[index];
  if (row === undefined) {
    return undefined;
  }
  switch (key) {
    case "ArrowDown":
      return focusAt(items, index + 1);
    case "ArrowUp":
      return focusAt(items, index - 1);
    case "Home":
      return focusAt(items, 0);
    case "End":
      return focusAt(items, items.length - 1);
    case "ArrowRight":
      return rightAct(row);
    case "ArrowLeft":
      return leftAct(row);
    case "Enter":
      return { kind: "choose", id: row.node.id };
    default:
      return Array.from(key).length === 1 && key.trim() !== ""
        ? letterAct(items, index, key, nameOf)
        : undefined;
  }
}
