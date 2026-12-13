/**
 * The raw tree of a parsed document: every JSON value, `null` and refused numbers included,
 * each with its rank in document order.
 */

/** The ranks of a raw value: its own, and that of the last value inside it. */
interface Ranks {
  /** The rank of the value in document order; the root is 0. */
  readonly rank: number;
  /** The rank of the last value inside it: its own rank for a scalar or an empty container. */
  readonly last: number;
}

/** One property of a raw object. */
export interface RawProperty {
  /** The name of the property, unescaped. */
  readonly name: string;
  /** The value of the property. */
  readonly raw: Raw;
}

/** A raw object: its properties in document order, each name once. */
export type RawObject = Ranks & {
  readonly kind: "object";
  readonly properties: readonly RawProperty[];
};

/** One value of the raw tree. */
export type Raw = Ranks &
  (
    | { readonly kind: "null" }
    | { readonly kind: "boolean"; readonly value: boolean }
    | { readonly kind: "number"; readonly integer: number | undefined; readonly binary: number }
    | { readonly kind: "text"; readonly value: string }
    | { readonly kind: "list"; readonly items: readonly Raw[] }
    | { readonly kind: "object"; readonly properties: readonly RawProperty[] }
  );
