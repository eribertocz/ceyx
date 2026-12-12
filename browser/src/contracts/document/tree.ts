/**
 * The tree of a document that strict reading accepted: no `null` and no number that is not a
 * safe integer (CON-1.9, CON-1.12), except in the values of Accipiter at the places the schema
 * marks (CON-1.27).
 */

import type { AccipiterValue } from "./accipiter-value";

/** `true` or `false`. */
export interface BooleanNode {
  /** The kind of node. */
  readonly kind: "boolean";
  /** The boolean. */
  readonly value: boolean;
}

/** An integer from −(2^53 − 1) to 2^53 − 1. */
export interface IntegerNode {
  /** The kind of node. */
  readonly kind: "integer";
  /** The safe integer. */
  readonly value: number;
}

/** A string. */
export interface TextNode {
  /** The kind of node. */
  readonly kind: "text";
  /** The text. */
  readonly value: string;
}

/** A list, in its order. */
export interface ListNode {
  /** The kind of node. */
  readonly kind: "list";
  /** The items, in order. */
  readonly items: readonly Node[];
}

/** One property of an object: its name and its value. */
export interface Property {
  /** The name of the property. */
  readonly name: string;
  /** The value of the property. */
  readonly node: Node;
}

/** An object: its properties in document order, each name once. */
export interface ObjectNode {
  /** The kind of node. */
  readonly kind: "object";
  /** The properties, in document order. */
  readonly properties: readonly Property[];
}

/** A value of Accipiter, at a place the schema of the contract marks (CON-1.27). */
export interface ValueNode {
  /** The kind of node. */
  readonly kind: "value";
  /** The value, kept with its form. */
  readonly value: AccipiterValue;
}

/** One value of a document. */
export type Node = BooleanNode | IntegerNode | TextNode | ListNode | ObjectNode | ValueNode;
