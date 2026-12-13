/**
 * The conversions the generated readers share: a node to a value of a generated type. A reader
 * runs only on a tree its schema accepted.
 */

import type { AccipiterValue } from "../document/accipiter-value";
import { Identifier } from "../document/identifier";
import type { Node, ObjectNode } from "../document/tree";

/** A present field whose value could not be converted. */
export const UNREADABLE: unique symbol = Symbol("unreadable");

/** The object `node`, when it is one. */
export function objectOf(node: Node): ObjectNode | undefined {
  return node.kind === "object" ? node : undefined;
}

/** The value of the field `name` of `object`. */
function fieldOf(object: ObjectNode, name: string): Node | undefined {
  return object.properties.find((property) => property.name === name)?.node;
}

/** The value of the field `name` of `object`, converted by `read`; `undefined` when absent or unreadable. */
export function required<T>(
  object: ObjectNode,
  name: string,
  read: (node: Node) => T | undefined,
): T | undefined {
  const node = fieldOf(object, name);
  return node === undefined ? undefined : read(node);
}

/**
 * The value of the field `name` of `object`, converted by `read`: `undefined` when it is absent,
 * [`UNREADABLE`] when it is present and cannot be converted.
 */
export function optional<T>(
  object: ObjectNode,
  name: string,
  read: (node: Node) => T | undefined,
): T | undefined | typeof UNREADABLE {
  const node = fieldOf(object, name);
  if (node === undefined) {
    return undefined;
  }
  return read(node) ?? UNREADABLE;
}

/** The text of `node`. */
export function convertText(node: Node): string | undefined {
  return node.kind === "text" ? node.value : undefined;
}

/** The integer of `node`. */
export function convertInteger(node: Node): number | undefined {
  return node.kind === "integer" ? node.value : undefined;
}

/** The boolean of `node`. */
export function convertBoolean(node: Node): boolean | undefined {
  return node.kind === "boolean" ? node.value : undefined;
}

/** The identifier of `node` (CON-1.6). */
export function convertIdentifier(node: Node): Identifier | undefined {
  return node.kind === "text" ? Identifier.parse(node.value) : undefined;
}

/** The node itself: a schema without `type` keeps the value as read. */
export function convertNode(node: Node): Node {
  return node;
}

/** The value of Accipiter of `node`, at a place its schema marks (CON-1.27). */
export function convertAccipiterValue(node: Node): AccipiterValue | undefined {
  return node.kind === "value" ? node.value : undefined;
}

/** The one of `values` that the text `node` is: a `const` or an `enum` of texts (ENG-3.8). */
export function convertClosed<T extends string>(node: Node, values: readonly T[]): T | undefined {
  return node.kind === "text" ? values.find((value) => value === node.value) : undefined;
}

/** The items of the list `node`, each converted by `read`. */
export function convertList<T>(
  node: Node,
  read: (node: Node) => T | undefined,
): readonly T[] | undefined {
  if (node.kind !== "list") {
    return undefined;
  }
  const items: T[] = [];
  for (const item of node.items) {
    const value = read(item);
    if (value === undefined) {
      return undefined;
    }
    items.push(value);
  }
  return items;
}

/**
 * The entries of the map `node`, each name an identifier and each value converted by `read`, in
 * the order of their names (CON-1.5).
 */
export function convertMap<T>(
  node: Node,
  read: (node: Node) => T | undefined,
): ReadonlyMap<string, T> | undefined {
  if (node.kind !== "object") {
    return undefined;
  }
  const entries: [string, T][] = [];
  for (const { name, node: inner } of node.properties) {
    const value = read(inner);
    if (Identifier.parse(name) === undefined || value === undefined) {
      return undefined;
    }
    entries.push([name, value]);
  }
  entries.sort(([left], [right]) => (left < right ? -1 : 1));
  return new Map(entries);
}
