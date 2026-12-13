/**
 * The values of a parsed document: `null`, numbers that are not safe integers and texts not in
 * NFC are findings; the rest becomes the tree (CON-1.9, CON-1.12). At the places the schema of
 * the contract marks, `null` and every number are kept as values of Accipiter (CON-1.27).
 */

import { type AccipiterValue, MarksCursor } from "./accipiter-value";
import { DocumentPosition, type ErrorCode, type Finding } from "./finding";
import type { JsonPointer } from "./pointer";
import type { Raw, RawObject } from "./raw";
import type { Node, ObjectNode } from "./tree";

/** What converting the values shares: the check of NFC and the findings so far. */
interface Conversion {
  /** Whether a text is in NFC. */
  readonly isNfc: (text: string) => boolean;
  /** The findings, in document order. */
  readonly findings: Finding[];
}

/**
 * The tree of the object `raw` at `place`, whose marked places are `marks`, and the findings of
 * its values in document order; the tree is complete only when there is no finding.
 */
export function convertObject(
  raw: RawObject,
  place: JsonPointer,
  isNfc: (text: string) => boolean,
  marks: MarksCursor = MarksCursor.of(undefined),
): { readonly tree: ObjectNode; readonly findings: readonly Finding[] } {
  const conversion: Conversion = { isNfc, findings: [] };
  return { tree: objectOf(raw, place, conversion, marks), findings: conversion.findings };
}

/** The object node of `raw` at `place`. */
function objectOf(
  raw: RawObject,
  place: JsonPointer,
  conversion: Conversion,
  marks: MarksCursor,
): ObjectNode {
  const properties = [];
  for (const property of raw.properties) {
    const inside = marks.property(property.name);
    const node = nodeOf(property.raw, place.property(property.name), conversion, inside);
    if (node !== undefined) {
      properties.push({ name: property.name, node });
    }
  }
  return { kind: "object", properties };
}

/** Adds the finding `code` at `place` for `raw`, and answers `undefined`. */
function refuse(conversion: Conversion, raw: Raw, place: JsonPointer, code: ErrorCode): undefined {
  const position = new DocumentPosition(raw.rank, false);
  conversion.findings.push({ code, place, position, accepted: [] });
  return undefined;
}

/** The node of `raw` at `place`, whose marked places are `marks`, or `undefined` after its finding. */
function nodeOf(
  raw: Raw,
  place: JsonPointer,
  conversion: Conversion,
  marks: MarksCursor,
): Node | undefined {
  if (!marks.isEmpty() && marks.isMarked()) {
    const value = valueOf(raw, place, conversion);
    return value === undefined ? undefined : { kind: "value", value };
  }
  switch (raw.kind) {
    case "null":
      return refuse(conversion, raw, place, "CYX_CON_VALUE_INVALID");
    case "number":
      return raw.integer === undefined
        ? refuse(conversion, raw, place, "CYX_CON_NUMBER_INVALID")
        : { kind: "integer", value: raw.integer };
    case "boolean":
      return { kind: "boolean", value: raw.value };
    case "text":
      return conversion.isNfc(raw.value)
        ? { kind: "text", value: raw.value }
        : refuse(conversion, raw, place, "CYX_CON_TEXT_NOT_NORMALIZED");
    case "list": {
      const items: Node[] = [];
      const inside = marks.item();
      raw.items.forEach((item, index) => {
        const node = nodeOf(item, place.index(index), conversion, inside);
        if (node !== undefined) {
          items.push(node);
        }
      });
      return { kind: "list", items };
    }
    case "object":
      return objectOf(raw, place, conversion, marks);
  }
}

/**
 * The value of Accipiter of `raw` at `place`, or `undefined` after the findings of its texts not
 * in NFC and of a number beyond the largest binary64 one (CON-1.27): `null` and every finite
 * number are kept.
 */
function valueOf(raw: Raw, place: JsonPointer, conversion: Conversion): AccipiterValue | undefined {
  switch (raw.kind) {
    case "null":
      return { kind: "null" };
    case "boolean":
      return { kind: "boolean", value: raw.value };
    case "number":
      return Number.isFinite(raw.binary)
        ? { kind: "number", value: raw.binary }
        : refuse(conversion, raw, place, "CYX_CON_NUMBER_INVALID");
    case "text":
      return conversion.isNfc(raw.value)
        ? { kind: "text", value: raw.value }
        : refuse(conversion, raw, place, "CYX_CON_TEXT_NOT_NORMALIZED");
    case "list": {
      const items = raw.items
        .map((item, index) => valueOf(item, place.index(index), conversion))
        .filter(isValue);
      return items.length === raw.items.length ? { kind: "list", items } : undefined;
    }
    case "object": {
      const properties = raw.properties.map((property) => ({
        name: property.name,
        value: valueOf(property.raw, place.property(property.name), conversion),
      }));
      const complete = properties.flatMap((property) =>
        property.value === undefined ? [] : [{ name: property.name, value: property.value }],
      );
      return complete.length === properties.length
        ? { kind: "object", properties: complete }
        : undefined;
    }
  }
}

/** Whether `value` is a value, not `undefined`. */
function isValue(value: AccipiterValue | undefined): value is AccipiterValue {
  return value !== undefined;
}
