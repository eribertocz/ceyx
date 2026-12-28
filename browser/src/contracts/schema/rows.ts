/**
 * The check of a `ceyx.panel_result` that its schema cannot say: each row has one cell for each
 * column (CON-10.15, CON-1.27).
 */

import type { PanelResultDocument } from "../../../generated/contracts/panel_result";
import type { Finding } from "../document/finding";
import { type Findings, findingsFrom } from "../document/findings";
import { JsonPointer } from "../document/pointer";
import type { PositionOf } from "./check";

/** The rows of a result. */
type Rows = PanelResultDocument["rows"];

/** Whether each of `rows` has `columns` cells. */
export function hasRowsOf(rows: Rows, columns: number): boolean {
  return rows === undefined || rows.every((row) => row.length === columns);
}

/** The findings at each row of `result` that does not have one cell for each column, if any. */
export function rowFindings(
  result: PanelResultDocument,
  positionOf: PositionOf,
): Findings | undefined {
  const columns = result.columns?.length ?? 0;
  if (hasRowsOf(result.rows, columns) && hasRowsOf(result.then?.rows, columns)) {
    return undefined;
  }
  const root = JsonPointer.root();
  return findingsFrom([
    ...findingsOf(result.rows, columns, root.property("rows"), positionOf),
    ...findingsOf(result.then?.rows, columns, root.property("then").property("rows"), positionOf),
  ]);
}

/** The findings at each of `rows`, the list at `place`, that does not have `columns` cells. */
function findingsOf(
  rows: Rows,
  columns: number,
  place: JsonPointer,
  positionOf: PositionOf,
): Finding[] {
  return (rows ?? []).flatMap((row, index) => {
    const at = place.index(index);
    return row.length === columns
      ? []
      : [{ code: "CYX_CON_VALUE_INVALID", place: at, position: positionOf(at), accepted: [] }];
  });
}
