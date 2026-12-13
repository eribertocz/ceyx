/**
 * The writings the generated writers share: a value of a generated type to a node, whose
 * canonical form (CON-1.5) is the document it was read from (CON-1.18). The order of the
 * properties of an object is free: `canonicalBytes` sorts them.
 */

import type { AccipiterValue } from "../document/accipiter-value";
import type { Identifier } from "../document/identifier";
import type { Node, ObjectNode, Property } from "../document/tree";

/** One named field of an object to write: its name and its node, `undefined` when it is absent. */
export type WrittenField = readonly [string, Node | undefined];

/** The node of the text `text`: a text, a closed text or a common form of text. */
export function writeText(text: string): Node {
  return { kind: "text", value: text };
}

/** The node of the safe integer `integer`. */
export function writeInteger(integer: number): Node {
  return { kind: "integer", value: integer };
}

/** The node of the boolean `boolean`. */
export function writeBoolean(boolean: boolean): Node {
  return { kind: "boolean", value: boolean };
}

/** The node of the identifier `identifier` (CON-1.6). */
export function writeIdentifier(identifier: Identifier): Node {
  return { kind: "text", value: identifier.text };
}

/** The node itself: a schema without `type` keeps the value as read. */
export function writeNode(node: Node): Node {
  return node;
}

/** The node of the value of Accipiter `value`, with its form (CON-1.27). */
export function writeAccipiterValue(value: AccipiterValue): Node {
  return { kind: "value", value };
}

/** The list of `items`, in order, each written by `write`. */
export function writeList<T>(items: readonly T[], write: (item: T) => Node): Node {
  return { kind: "list", items: items.map(write) };
}

/** The object of the map `entries`: one property per entry, its name the key, its value written by `write`. */
export function writeMap<T>(entries: ReadonlyMap<string, T>, write: (entry: T) => Node): Node {
  return {
    kind: "object",
    properties: [...entries].map(([name, entry]) => ({ name, node: write(entry) })),
  };
}

/** The node of `value` written by `write`, or `undefined` when `value` is absent. */
export function writeOptional<T>(
  value: T | undefined,
  write: (value: T) => Node,
): Node | undefined {
  return value === undefined ? undefined : write(value);
}

/** The object of `fields`, leaving out those that are absent. */
export function writeObject(fields: readonly WrittenField[]): Node {
  return { kind: "object", properties: present(fields) };
}

/**
 * The object kept as it was read, `asRead`, with its named fields `fields` written from their
 * values: the fields the schema does not name stay as read, and a named field that is absent is
 * left out.
 */
export function writeKeptObject(asRead: ObjectNode, fields: readonly WrittenField[]): Node {
  const others = asRead.properties.filter(({ name }) => !fields.some(([named]) => named === name));
  return { kind: "object", properties: [...others, ...present(fields)] };
}

/** The properties of the fields of `fields` that are present. */
function present(fields: readonly WrittenField[]): Property[] {
  return fields.flatMap(([name, node]) => (node === undefined ? [] : [{ name, node }]));
}
