/**
 * The schema part of strict reading (CON-1.2, CON-1.26): every keyword of a contract's schema
 * applied to a document the part without a schema accepted, with the findings of CON-1.19.
 */

import type {
  AcceptedValue,
  DocumentPosition,
  ErrorCode,
  Finding,
  LimitName,
} from "../document/finding";
import { type Findings, findingsFrom } from "../document/findings";
import { Identifier } from "../document/identifier";
import { JsonPointer } from "../document/pointer";
import type { Node, Property } from "../document/tree";
import {
  type Branch,
  type Condition,
  type Schema,
  type SchemaReference,
  hasType,
  isOneOf,
  resolveSchema,
} from "./schema";

/** The fields of the envelope, which the envelope check of strict reading checked at the root. */
const ENVELOPE = ["contract", "contract_version"];

/** The position of a place in the document read (CON-1.19). */
export type PositionOf = (place: JsonPointer) => DocumentPosition;

/** The outcome of the schema part: the typed value, or its findings (at least one). */
export type Reading<T> =
  { readonly ok: true; readonly value: T } | { readonly ok: false; readonly findings: Findings };

/**
 * Checks `tree`, whose places have the positions `positionOf`, with `schema`, and converts it
 * with `convert`. The root's `contract` and `contract_version` are not checked.
 *
 * The findings are sorted and capped (CON-1.19). A tree the schema accepts and `convert` cannot
 * convert is a defect of the generator; it is refused with `CYX_CON_VALUE_INVALID` at the root
 * rather than read in part.
 */
export function readTree<T>(
  tree: Node,
  positionOf: PositionOf,
  schema: SchemaReference,
  convert: (node: Node) => T | undefined,
): Reading<T> {
  const checker = new Checker(positionOf);
  checker.value(resolveSchema(schema), tree, JsonPointer.root(), "", true);
  if (checker.findings.length > 0) {
    return { ok: false, findings: findingsFrom(checker.findings) };
  }
  const value = convert(tree);
  if (value === undefined) {
    const root = JsonPointer.root();
    const finding: Finding = {
      code: "CYX_CON_VALUE_INVALID",
      place: root,
      position: positionOf(root),
      accepted: [],
    };
    return { ok: false, findings: findingsFrom([finding]) };
  }
  return { ok: true, value };
}

/**
 * Whether `condition` holds on the object `node`: every field of its `required` is present and
 * every field of its `properties` that is present has one of its values.
 */
export function holds(condition: Condition, node: Node): boolean {
  const properties = propertiesOf(node);
  const present = condition.whenPresent.every((name) => propertyOf(properties, name) !== undefined);
  return (
    present &&
    condition.whenValues.every(([name, values]) => {
      const value = propertyOf(properties, name);
      return value === undefined || isOneOf(values, value);
    })
  );
}

/** The findings of one tree, as they are found. */
class Checker {
  /** The positions of the places of the tree. */
  readonly #positionOf: PositionOf;
  /** The findings so far. */
  readonly findings: Finding[] = [];

  constructor(positionOf: PositionOf) {
    this.#positionOf = positionOf;
  }

  /** Adds the finding `code` at `place`, with the values `accepted`. */
  #add(code: ErrorCode, place: JsonPointer, accepted: readonly AcceptedValue[] = []): void {
    this.findings.push({ code, place, position: this.#positionOf(place), accepted });
  }

  /**
   * Checks `node` at `place` with `schema`. `field` is the name of the nearest field, which names
   * its limits (CON-1.13); `atRoot` tells that `node` is the root of the document.
   */
  value(schema: Schema, node: Node, place: JsonPointer, field: string, atRoot: boolean): void {
    if (schema.oneOf !== undefined && schema.oneOf.length > 0) {
      this.#oneOf(schema, schema.oneOf, node, place, field);
      return;
    }
    if (schema.valueType !== undefined && !hasType(schema.valueType, node)) {
      this.#add(schema.failure, place);
      return;
    }
    if (schema.accepted !== undefined && !isOneOf(schema.accepted, node)) {
      const accepted: AcceptedValue[] = schema.accepted.texts.map((value) => ({
        kind: "text",
        value,
      }));
      if (schema.accepted.boolean !== undefined) {
        accepted.push({ kind: "boolean", value: schema.accepted.boolean });
      }
      this.#add(schema.code ?? "CYX_CON_VALUE_INVALID", place, accepted);
    }
    switch (node.kind) {
      case "text":
        this.#text(schema, node.value, place, field);
        return;
      case "integer":
        this.#integer(schema, node.value, place);
        return;
      case "list":
        this.#list(schema, node.items, place, field);
        return;
      case "object":
        this.#object(schema, node, place, field, atRoot);
        return;
      case "boolean":
      case "value":
        return;
    }
  }

  /** `oneOf`: the findings of the alternative of the type of `node`, or one finding when none has it. */
  #oneOf(
    schema: Schema,
    alternatives: readonly SchemaReference[],
    node: Node,
    place: JsonPointer,
    field: string,
  ): void {
    const alternative = alternatives
      .map(resolveSchema)
      .find((candidate) => candidate.valueType !== undefined && hasType(candidate.valueType, node));
    if (alternative === undefined) {
      this.#add(schema.failure, place);
    } else {
      this.value(alternative, node, place, field, false);
    }
  }

  /** `minLength`, `maxLength` and `pattern`; lengths count code points (CON-1.13). */
  #text(schema: Schema, text: string, place: JsonPointer, field: string): void {
    const length = Array.from(text).length;
    if (schema.minLength !== undefined && length < schema.minLength) {
      this.#add("CYX_CON_VALUE_INVALID", place);
    }
    if (schema.maxLength !== undefined && length > schema.maxLength) {
      this.#overLimit(place, `${field}_length`, schema.maxLength, undefined);
    }
    if (schema.pattern !== undefined && !schema.pattern(text)) {
      this.#add(schema.failure, place);
    }
  }

  /** `minimum` and `maximum`. */
  #integer(schema: Schema, value: number, place: JsonPointer): void {
    const below = schema.minimum !== undefined && value < schema.minimum;
    const above = schema.maximum !== undefined && value > schema.maximum;
    if (below || above) {
      this.#add("CYX_CON_VALUE_INVALID", place);
    }
  }

  /** `minItems`, `maxItems` and `items`; the field of an item is the list. */
  #list(schema: Schema, items: readonly Node[], place: JsonPointer, field: string): void {
    if (schema.minItems !== undefined && items.length < schema.minItems) {
      this.#add("CYX_CON_VALUE_INVALID", place);
    }
    if (schema.maxItems !== undefined && items.length > schema.maxItems) {
      this.#overLimit(place, `${field}_items`, schema.maxItems, schema.code);
    }
    if (schema.items !== undefined) {
      const itemSchema = resolveSchema(schema.items);
      items.forEach((item, index) => {
        this.value(itemSchema, item, place.index(index), field, false);
      });
    }
  }

  /**
   * The finding of the limit `maximum` named `limit` at `place`: `CYX_CON_LIMIT` with the limit
   * named (CON-1.13), or `code`, from `x-ceyx-code`, without it. A limit that is not an
   * identifier (a field at the root, which has no name) is not named.
   */
  #overLimit(
    place: JsonPointer,
    limit: LimitName,
    maximum: number,
    code: ErrorCode | undefined,
  ): void {
    const accepted: AcceptedValue[] = [{ kind: "integer", value: maximum }];
    const position = this.#positionOf(place);
    if (code === undefined && Identifier.parse(limit) !== undefined) {
      this.findings.push({
        code: "CYX_CON_LIMIT",
        place,
        position,
        accepted,
        limit: { name: limit, value: maximum },
      });
    } else {
      this.findings.push({ code: code ?? "CYX_CON_LIMIT", place, position, accepted });
    }
  }

  /** The keywords of the object `node`: fields, counts, `required`, `dependentRequired` and conditions. */
  #object(schema: Schema, node: Node, place: JsonPointer, field: string, atRoot: boolean): void {
    const properties = propertiesOf(node);
    this.#fields(schema, properties, place, field, atRoot);
    const tooFew = schema.minProperties !== undefined && properties.length < schema.minProperties;
    const tooMany = schema.maxProperties !== undefined && properties.length > schema.maxProperties;
    if (tooFew || tooMany) {
      this.#add("CYX_CON_VALUE_INVALID", place);
    }
    this.#missing(schema.required ?? [], properties, place);
    for (const [name, needed] of schema.dependentRequired ?? []) {
      if (propertyOf(properties, name) !== undefined) {
        this.#missing(needed, properties, place);
      }
    }
    for (const condition of schema.conditions ?? []) {
      const branch = holds(condition, node) ? condition.then : condition.otherwise;
      if (branch !== undefined) {
        this.#branch(branch, node, place, field, atRoot);
      }
    }
  }

  /**
   * The fields of an object at `place`, the value of `field`: each named one with its schema,
   * each other one unknown where `additionalProperties` is `false`, or an entry of a map where
   * it is a schema.
   */
  #fields(
    schema: Schema,
    properties: readonly Property[],
    place: JsonPointer,
    field: string,
    atRoot: boolean,
  ): void {
    for (const { name, node } of properties) {
      if (atRoot && ENVELOPE.includes(name)) {
        continue;
      }
      const childPlace = place.property(name);
      const named = schema.properties?.find(([known]) => known === name);
      if (named !== undefined) {
        this.value(resolveSchema(named[1]), node, childPlace, name, false);
      } else if (schema.closed === true) {
        this.#add(schema.code ?? "CYX_CON_UNKNOWN_FIELD", childPlace);
      } else if (schema.entries !== undefined) {
        this.#entry(schema, name, node, childPlace, field);
      }
    }
  }

  /**
   * The entry `name` of a map at `place`, the value of `field`: `CYX_CON_VALUE_INVALID` when its
   * name breaks the `pattern` of `propertyNames`, and nothing inside it checked; otherwise its
   * value checked by the schema of the entries. The field of an entry is the map.
   */
  #entry(schema: Schema, name: string, node: Node, place: JsonPointer, field: string): void {
    const pattern = schema.names === undefined ? undefined : resolveSchema(schema.names).pattern;
    if (pattern !== undefined && !pattern(name)) {
      this.#add("CYX_CON_VALUE_INVALID", place);
    } else if (schema.entries !== undefined) {
      this.value(resolveSchema(schema.entries), node, place, field, false);
    }
  }

  /** `CYX_CON_FIELD_MISSING` at each field of `names` absent from `properties`. */
  #missing(names: readonly string[], properties: readonly Property[], place: JsonPointer): void {
    for (const name of names) {
      if (propertyOf(properties, name) === undefined) {
        this.#add("CYX_CON_FIELD_MISSING", place.property(name));
      }
    }
  }

  /**
   * The `then` or `else` that applies to the object `node` at `place`, the value of `field`: the
   * schema of its `$ref`, its `required`, its `not` and its patterns.
   */
  #branch(branch: Branch, node: Node, place: JsonPointer, field: string, atRoot: boolean): void {
    if (branch.schema !== undefined) {
      this.value(resolveSchema(branch.schema), node, place, field, atRoot);
    }
    const properties = propertiesOf(node);
    this.#missing(branch.required, properties, place);
    for (const name of branch.forbidden) {
      if (propertyOf(properties, name) !== undefined) {
        this.#add("CYX_CON_VALUE_INVALID", place.property(name));
      }
    }
    for (const [name, matches] of branch.patterns) {
      const value = propertyOf(properties, name);
      if (value?.kind === "text" && !matches(value.value)) {
        this.#add("CYX_CON_VALUE_INVALID", place.property(name));
      }
    }
  }
}

/** The properties of `node`; none when it is not an object. */
function propertiesOf(node: Node): readonly Property[] {
  return node.kind === "object" ? node.properties : [];
}

/** The value of the property `name` of `properties`, when present. */
function propertyOf(properties: readonly Property[], name: string): Node | undefined {
  return properties.find((property) => property.name === name)?.node;
}
