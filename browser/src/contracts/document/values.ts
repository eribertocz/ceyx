/**
 * The values of a parsed document: `null`, numbers that are not safe integers and texts not in
 * NFC are findings; the rest becomes the tree (CON-1.9, CON-1.12).
 */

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
 * The tree of the object `raw` at `place`, and the findings of its values in document order;
 * the tree is complete only when there is no finding.
 */
export function convertObject(
  raw: RawObject,
  place: JsonPointer,
  isNfc: (text: string) => boolean,
): { readonly tree: ObjectNode; readonly findings: readonly Finding[] } {
  const conversion: Conversion = { isNfc, findings: [] };
  return { tree: objectOf(raw, place, conversion), findings: conversion.findings };
}

/** The object node of `raw` at `place`. */
function objectOf(raw: RawObject, place: JsonPointer, conversion: Conversion): ObjectNode {
  const properties = [];
  for (const property of raw.properties) {
    const node = nodeOf(property.raw, place.property(property.name), conversion);
    if (node !== undefined) {
      properties.push({ name: property.name, node });
    }
  }
  return { kind: "object", properties };
}

/** The node of `raw` at `place`, or `undefined` after adding its finding. */
function nodeOf(raw: Raw, place: JsonPointer, conversion: Conversion): Node | undefined {
  const refuse = (code: ErrorCode): undefined => {
    const position = new DocumentPosition(raw.rank, false);
    conversion.findings.push({ code, place, position, accepted: [] });
    return undefined;
  };
  switch (raw.kind) {
    case "null":
      return refuse("CYX_CON_VALUE_INVALID");
    case "number":
      return raw.integer === undefined
        ? refuse("CYX_CON_NUMBER_INVALID")
        : { kind: "integer", value: raw.integer };
    case "boolean":
      return { kind: "boolean", value: raw.value };
    case "text":
      return conversion.isNfc(raw.value)
        ? { kind: "text", value: raw.value }
        : refuse("CYX_CON_TEXT_NOT_NORMALIZED");
    case "list": {
      const items: Node[] = [];
      raw.items.forEach((item, index) => {
        const node = nodeOf(item, place.index(index), conversion);
        if (node !== undefined) {
          items.push(node);
        }
      });
      return { kind: "list", items };
    }
    case "object":
      return objectOf(raw, place, conversion);
  }
}
