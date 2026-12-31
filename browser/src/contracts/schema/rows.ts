/**
 * The checks of a `ceyx.panel_result` that its schema cannot say: each row, those of the parts of a
 * card included, has one cell for each column, and each calculated column one value for each row
 * (CON-10.15, CON-10.19, CON-1.27).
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

/**
 * The findings at each row of `result` that does not have one cell for each column, and at the
 * values of each calculated column that does not have one for each row, if any.
 */
export function rowFindings(
  result: PanelResultDocument,
  positionOf: PositionOf,
): Findings | undefined {
  const columns = result.columns?.length ?? 0;
  const root = JsonPointer.root();
  const findings = [
    ...findingsOf(result.rows, columns, root.property("rows"), positionOf),
    ...findingsOf(result.then?.rows, columns, root.property("then").property("rows"), positionOf),
    ...partFindings(result, root.property("parts"), positionOf),
    ...calculatedFindings(result, root.property("calculated"), positionOf),
  ];
  return findings.length === 0 ? undefined : findingsFrom(findings);
}

/** The findings at the rows of each part of a card, in the list at `place`. */
function partFindings(
  { parts }: PanelResultDocument,
  place: JsonPointer,
  positionOf: PositionOf,
): Finding[] {
  return (parts ?? []).flatMap(({ columns, rows }, index) =>
    findingsOf(rows, columns.length, place.index(index).property("rows"), positionOf),
  );
}

/** The findings at the values of each calculated column, in the list at `place`. */
function calculatedFindings(
  { calculated, rows }: PanelResultDocument,
  place: JsonPointer,
  positionOf: PositionOf,
): Finding[] {
  return (calculated ?? []).flatMap(({ values }, index) =>
    rows === undefined || values.length === rows.length
      ? []
      : [invalidAt(place.index(index).property("values"), positionOf)],
  );
}

/** The finding that the value at `place` is not accepted. */
function invalidAt(place: JsonPointer, positionOf: PositionOf): Finding {
  return { code: "CYX_CON_VALUE_INVALID", place, position: positionOf(place), accepted: [] };
}

/** The findings at each of `rows`, the list at `place`, that does not have `columns` cells. */
function findingsOf(
  rows: Rows,
  columns: number,
  place: JsonPointer,
  positionOf: PositionOf,
): Finding[] {
  return (rows ?? []).flatMap((row, index) =>
    row.length === columns ? [] : [invalidAt(place.index(index), positionOf)],
  );
}
