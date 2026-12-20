/**
 * The sort of a List with columns (DSG-10.3): a header that sorts is a button inside a
 * `columnheader` with `aria-sort`. Pressing the header of the column sorted turns its direction;
 * pressing another sorts by it, ascending.
 */

/** The direction of a sort. */
export type SortDirection = "ascending" | "descending";

/** The column a list is sorted by, and in which direction. */
export interface Sort<Column extends string> {
  /** The column. */
  readonly column: Column;
  /** The direction. */
  readonly direction: SortDirection;
}

/** The sort after the header of `column` is pressed, from `current`. */
export function nextSort<Column extends string>(
  current: Sort<Column> | undefined,
  column: Column,
): Sort<Column> {
  if (current?.column === column && current.direction === "ascending") {
    return { column, direction: "descending" };
  }
  return { column, direction: "ascending" };
}

/** The `aria-sort` of the header of `column` under `current`. */
export function ariaSortOf<Column extends string>(
  current: Sort<Column> | undefined,
  column: Column,
): SortDirection | "none" {
  return current?.column === column ? current.direction : "none";
}
