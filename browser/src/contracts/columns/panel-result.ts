/**
 * The check of the values of Accipiter of a `ceyx.panel_result` against its columns (CON-1.27,
 * CON-10.15), the part of its reader after the schema part: each row of `rows` and of
 * `then.rows` has one cell per column, in the form of its column, and the value of each member
 * is in the form of the only column.
 */

import type { PanelResultDocument, PanelResultRows } from "../../../generated/contracts/panel_result";
import type { AccipiterValue } from "../document/accipiter-value";
import type { Finding } from "../document/finding";
import { findingsFrom } from "../document/findings";
import { JsonPointer } from "../document/pointer";
import type { PositionOf, Reading } from "../schema/check";
import { type ValueType, failingPlaces } from "./value-form";

/** A column as the check reads it: its type, with its parameters, and whether it holds `null`. */
type CheckedColumn = ValueType & { readonly nullable: boolean };

/**
 * Checks the values of `document`, which the schema part accepted, against its columns, the
 * positions of its places being `positionOf`: `document` itself when every value is in the
 * form of its column; otherwise every `CYX_CON_VALUE_INVALID` found, sorted and capped
 * (CON-1.19). Nothing is converted (CON-10.7).
 */
export function checkPanelResultValues(
  document: PanelResultDocument,
  positionOf: PositionOf,
): Reading<PanelResultDocument> {
  const places = invalidPlaces(document);
  if (places.length === 0) {
    return { ok: true, value: document };
  }
  const findings = places.map(
    (place): Finding => ({ code: "CYX_CON_VALUE_INVALID", place, position: positionOf(place), accepted: [] }),
  );
  return { ok: false, findings: findingsFrom(findings) };
}

/** The places of `document` whose value is not in the form of its column, in no order. */
function invalidPlaces(document: PanelResultDocument): JsonPointer[] {
  const root = JsonPointer.root();
  const columns = document.columns ?? [];
  const places = rowFailures(document.rows, columns, root.property("rows"));
  const then = root.property("then");
  places.push(...rowFailures(document.then?.rows, columns, then.property("rows")));
  if (document.members !== undefined) {
    places.push(...memberFailures(document, root.property("members")));
  }
  return places;
}

/** The failing places of `rows` at `place`, against `columns`. */
function rowFailures(rows: PanelResultRows | undefined, columns: readonly CheckedColumn[], place: JsonPointer): JsonPointer[] {
  return (rows ?? []).flatMap((row, index) => {
    const rowPlace = place.index(index);
    if (row.length !== columns.length) {
      return [rowPlace];
    }
    return row.flatMap((cell, position) => cellFailures(cell, columns[position], rowPlace.index(position)));
  });
}

/**
 * The failing places of the members of `document` at `place`: `place` itself when `columns` does
 * not hold exactly one item; otherwise those of each `value` against that item.
 */
function memberFailures(document: PanelResultDocument, place: JsonPointer): JsonPointer[] {
  const columns = document.columns ?? [];
  const only = columns.length === 1 ? columns[0] : undefined;
  if (only === undefined) {
    return [place];
  }
  return (document.members ?? []).flatMap((member, index) =>
    cellFailures(member.value, only, place.index(index).property("value")),
  );
}

/** The failing places of `value` at `place`, against `column`: `null` only where it is nullable. */
function cellFailures(value: AccipiterValue, column: CheckedColumn | undefined, place: JsonPointer): JsonPointer[] {
  if (column === undefined) {
    return [place];
  }
  if (value.kind === "null") {
    return column.nullable ? [] : [place];
  }
  return failingPlaces(value, column, place);
}
