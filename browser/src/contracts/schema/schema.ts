/**
 * The schema of a contract as the generated readers hold it: the keywords of the closed subset
 * of JSON Schema of CON-1.26, written by the generator as data (`browser/generated/contracts/`).
 */

import type { ErrorCode } from "../document/finding";
import type { Node } from "../document/tree";

/** A `type` of CON-1.26, as the kind of node that has it. */
export type ValueType = "object" | "text" | "integer" | "boolean" | "list";

/** Whether `node` has the type `valueType`. */
export function hasType(valueType: ValueType, node: Node): boolean {
  return node.kind === valueType;
}

/** The values of a `const` or an `enum`: texts, or the one boolean of a `const`. */
export interface Closed {
  /** The texts, in their order. */
  readonly texts: readonly string[];
  /** The boolean of a `const` `true` or `false`. */
  readonly boolean?: boolean;
}

/** Whether `node` is one of the values of `closed`. */
export function isOneOf(closed: Closed, node: Node): boolean {
  if (node.kind === "text") {
    return closed.texts.includes(node.value);
  }
  return node.kind === "boolean" && closed.boolean === node.value;
}

/** The function of the table of patterns that matches one pattern. */
export type Pattern = (text: string) => boolean;

/** A schema itself, or a function that gives it: a schema that names another by `$ref`. */
export type SchemaReference = Schema | (() => Schema);

/** The schema `reference` gives. */
export function resolveSchema(reference: SchemaReference): Schema {
  return typeof reference === "function" ? reference() : reference;
}

/** One schema: the keywords it holds. An absent keyword is absent or empty. */
export interface Schema {
  /** `type`. */
  readonly valueType?: ValueType;
  /**
   * The code of a wrong `type` or a broken `pattern`: `CYX_CON_ID_INVALID` for the forms `id`
   * and `draft_id`, `CYX_CON_VALUE_INVALID` otherwise.
   */
  readonly failure: "CYX_CON_VALUE_INVALID" | "CYX_CON_ID_INVALID";
  /** `x-ceyx-code`: the code the findings of `enum`, `const`, `additionalProperties` and `maxItems` take. */
  readonly code?: ErrorCode;
  /** `const` or `enum`: the accepted values, in their order. */
  readonly accepted?: Closed;
  /** `minLength`. */
  readonly minLength?: number;
  /** `maxLength`. */
  readonly maxLength?: number;
  /** `pattern`. */
  readonly pattern?: Pattern;
  /** `minimum`. */
  readonly minimum?: number;
  /** `maximum`. */
  readonly maximum?: number;
  /** `minItems`. */
  readonly minItems?: number;
  /** `maxItems`. */
  readonly maxItems?: number;
  /** `minProperties`. */
  readonly minProperties?: number;
  /** `maxProperties`. */
  readonly maxProperties?: number;
  /** `items`. */
  readonly items?: SchemaReference;
  /** `properties`, by name. */
  readonly properties?: readonly (readonly [string, SchemaReference])[];
  /** `additionalProperties: false`. */
  readonly closed?: boolean;
  /** `additionalProperties` as a schema, beside `propertyNames`: the object is a map of these entries. */
  readonly entries?: SchemaReference;
  /** `propertyNames`: the schema of the name of each entry of a map, whose `pattern` each name matches. */
  readonly names?: SchemaReference;
  /** `required`. */
  readonly required?: readonly string[];
  /** `dependentRequired`: a field and the fields it needs. */
  readonly dependentRequired?: readonly (readonly [string, readonly string[]])[];
  /** The `if` of the schema and those of `allOf`, in order. */
  readonly conditions?: readonly Condition[];
  /** `oneOf`. */
  readonly oneOf?: readonly SchemaReference[];
}

/** An `if` with its `then` and `else`. */
export interface Condition {
  /** The `required` of `if`. */
  readonly whenPresent: readonly string[];
  /** The `properties` of `if`: a field and the values of its `const` or `enum`. */
  readonly whenValues: readonly (readonly [string, Closed])[];
  /** `then`. */
  readonly then?: Branch;
  /** `else`. */
  readonly otherwise?: Branch;
}

/** A `then` or an `else`. */
export interface Branch {
  /** A `$ref` alone: the schema it names, applied to the same value. */
  readonly schema?: SchemaReference;
  /** `required`. */
  readonly required: readonly string[];
  /** The field of `not: {"required": [field]}`. */
  readonly forbidden: readonly string[];
  /** `properties` whose schemas hold only `pattern`. */
  readonly patterns: readonly (readonly [string, Pattern])[];
}
