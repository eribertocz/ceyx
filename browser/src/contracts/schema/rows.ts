/**
 * The checks of a `ceyx.panel_result` that its schema cannot say: each row, those of the parts of a
 * card included, has one cell for each column, each cell and each member is of its column, and each
 * calculated column has one value for each row (CON-10.15, CON-10.19, CON-1.27).
 */

import type { PanelResultDocument } from "../../../generated/contracts/panel_result";
import type { AccipiterValue } from "../document/accipiter-value";
import type { Finding } from "../document/finding";
import { type Findings, findingsFrom } from "../document/findings";
import { JsonPointer } from "../document/pointer";
import { refusedPlaces } from "./cell-form";
import type { PositionOf } from "./check";

/** The rows of a result. */
type Rows = PanelResultDocument["rows"];

/** The columns of a result. */
type Columns = NonNullable<PanelResultDocument["columns"]>;

/** Whether each of `rows` has one cell for each of `columns`, each of its column. */
export function hasRowsOf(rows: Rows, columns: Columns): boolean {
  return refusedRows(rows, columns, JsonPointer.root()).length === 0;
}

/**
 * The findings at each row of `result` that does not have one cell for each column, at each cell
 * and each member that is not of its column, and at the values of each calculated column that does
 * not have one for each row, if any.
 */
export function rowFindings(
  result: PanelResultDocument,
  positionOf: PositionOf,
): Findings | undefined {
  const columns = result.columns ?? [];
  const root = JsonPointer.root();
  const refused = [
    ...refusedRows(result.rows, columns, root.property("rows")),
    ...refusedRows(result.then?.rows, columns, root.property("then").property("rows")),
    ...refusedParts(result.parts, root.property("parts")),
    ...refusedMembers(result.members, columns, root.property("members")),
    ...refusedCalculated(result, root.property("calculated")),
  ];
  const findings = refused.map((place): Finding => ({
    code: "CYX_CON_VALUE_INVALID",
    place,
    position: positionOf(place),
    accepted: [],
  }));
  return findings.length === 0 ? undefined : findingsFrom(findings);
}

/** The places refused in the rows of each of `parts`, the list at `place`, against its own columns. */
function refusedParts(
  parts: PanelResultDocument["parts"],
  place: JsonPointer,
): readonly JsonPointer[] {
  return (parts ?? []).flatMap(({ columns, rows }, index) =>
    refusedRows(rows, columns, place.index(index).property("rows")),
  );
}

/** The places of the values of each calculated column that are not one for each row, in the list at `place`. */
function refusedCalculated(
  { calculated, rows }: PanelResultDocument,
  place: JsonPointer,
): readonly JsonPointer[] {
  return (calculated ?? []).flatMap(({ values }, index) =>
    rows === undefined || values.length === rows.length
      ? []
      : [place.index(index).property("values")],
  );
}

/**
 * The place of each of `rows`, the list at `place`, that does not have one cell for each of
 * `columns`, and of each cell that is not of its column.
 */
function refusedRows(rows: Rows, columns: Columns, place: JsonPointer): readonly JsonPointer[] {
  return (rows ?? []).flatMap((row, rowIndex) => {
    const rowPlace = place.index(rowIndex);
    return row.length === columns.length
      ? columns.flatMap((column, index) => refusedCell(row[index], column, rowPlace.index(index)))
      : [rowPlace];
  });
}

/**
 * The place of each value of `members`, the list at `place`, that is not of the only one of
 * `columns`; `place` itself when they are not exactly one.
 */
function refusedMembers(
  members: PanelResultDocument["members"],
  columns: Columns,
  place: JsonPointer,
): readonly JsonPointer[] {
  const [column] = columns;
  if (members === undefined) {
    return [];
  }
  return column === undefined || columns.length > 1
    ? [place]
    : members.flatMap(({ value }, index) =>
        refusedCell(value, column, place.index(index).property("value")),
      );
}

/** The places of what is not of `column` in `cell`, the value at `place`. */
function refusedCell(
  cell: AccipiterValue | undefined,
  column: Columns[number],
  place: JsonPointer,
): readonly JsonPointer[] {
  if (cell === undefined || (cell.kind === "null" && column.nullable)) {
    return [];
  }
  return refusedPlaces(cell, column, place);
}
