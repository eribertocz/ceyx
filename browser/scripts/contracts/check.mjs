// @ts-check
/**
 * The check of one schema file against the closed subset of JSON Schema of CON-1.26.
 */

import {
  Refusal,
  asList,
  asObject,
  asText,
  child,
  isCount,
  objectsOf,
  sortedEntries,
} from "./json.mjs";
import {
  FORM_REFERENCE,
  LOCAL_REFERENCE,
  PATTERNS,
  SCHEMA_SUFFIX,
  TYPES,
  VALUES_FORM,
  VALUES_KEYWORD,
  allows,
  combinations,
  dependenciesValid,
  isIdentifierNames,
  isValuePlace,
  namesOf,
  requiredKeywords,
} from "./subset.mjs";
import { repeatedName } from "./text.mjs";

/**
 * @typedef {import("./json.mjs").Json} Json
 * @typedef {import("./json.mjs").JsonObject} JsonObject
 * @typedef {import("./subset.mjs").Known} Known
 * @typedef {import("./subset.mjs").Place} Place
 */
/**
 * The schema of the file `file` whose text is `text`, or why it is refused (CON-1.26); `contract`
 * is the contract of the file, `undefined` for the common forms and the test schemas.
 * @param {string} text
 * @param {{ common: boolean, own: string | undefined }} file
 * @param {Known} known
 * @returns {JsonObject}
 */
export function checkText(text, file, known) {
  /** @type {Json} */
  let schema;
  try {
    schema = JSON.parse(text);
  } catch (error) {
    throw new Refusal(
      "",
      `the schema is not valid JSON: ${error instanceof Error ? error.message : ""}`,
    );
  }
  const repeated = repeatedName(text);
  if (repeated !== undefined) {
    throw new Refusal(repeated, "a property name is repeated in its object");
  }
  const root = asObject(schema);
  if (root === undefined) {
    throw new Refusal("", "a schema is an object");
  }
  new Checker(file.common, file.own, known, root).schema(root, "", "root", []);
  return root;
}

/** The check of one file. */
export class Checker {
  /**
   * @param {boolean} common whether the file is `common.schema.json`
   * @param {string | undefined} own the contract of the file, which names itself only by `#`
   * @param {Known} known what the schema may name outside itself
   * @param {JsonObject} root the whole schema, whose `$defs` a `$ref` may name
   */
  constructor(common, own, known, root) {
    this.common = common;
    this.own = own;
    this.known = known;
    this.root = root;
  }

  /**
   * Checks the schema `value` at `pointer`, written at `place`; `outer` are the properties of the
   * object an `if`, `then`, `else` or `not` speaks of.
   * @param {Json | undefined} value
   * @param {string} pointer
   * @param {Place} place
   * @param {string[]} outer
   */
  schema(value, pointer, place, outer) {
    const object = asObject(value);
    if (object === undefined) {
      throw new Refusal(pointer, "a schema is an object");
    }
    if (
      allows(place, VALUES_KEYWORD) &&
      VALUES_KEYWORD in object &&
      Object.keys(object).length > 1
    ) {
      throw new Refusal(
        child(pointer, VALUES_KEYWORD),
        "`x-ceyx-values` stands alone in its schema",
      );
    }
    if ("$ref" in object) {
      this.reference(object, pointer, place);
      return;
    }
    const fields = isValuePlace(place) ? this.fieldsOf(object) : outer;
    for (const [keyword, inner] of sortedEntries(object)) {
      const at = child(pointer, keyword);
      if (!allows(place, keyword)) {
        throw new Refusal(at, "a keyword the table of CON-1.26 does not accept here");
      }
      this.keyword(keyword, inner, at, place, fields);
    }
    requiredKeywords(object, pointer, place);
    combinations(object, pointer);
  }

  /**
   * The fields of the object schema `object`: its `properties`, and those of the `$defs` entries
   * its `then` and `else` name, the forms of a tagged choice.
   * @param {JsonObject} object
   * @returns {string[]}
   */
  fieldsOf(object) {
    /** @type {JsonObject[]} */
    const schemas = [object];
    const conditions = [...objectsOf(object.allOf), object];
    for (const condition of conditions) {
      for (const branch of [condition.then, condition.else]) {
        const target = asText(asObject(branch)?.$ref);
        const entry = target?.startsWith(LOCAL_REFERENCE)
          ? asObject(asObject(this.root.$defs)?.[target.slice(LOCAL_REFERENCE.length)])
          : undefined;
        if (entry !== undefined) {
          schemas.push(entry);
        }
      }
    }
    return schemas.flatMap((schema) => Object.keys(asObject(schema.properties) ?? {}));
  }

  /**
   * Checks a `$ref`: alone, to a schema that exists.
   * @param {JsonObject} object
   * @param {string} pointer
   * @param {Place} place
   */
  reference(object, pointer, place) {
    const at = child(pointer, "$ref");
    if (Object.keys(object).length !== 1) {
      throw new Refusal(at, "`$ref` is alone, with no other keyword");
    }
    if (place !== "form" && place !== "inner" && place !== "branch") {
      throw new Refusal(at, "`$ref` is not accepted here");
    }
    if (this.targetType(asText(object.$ref) ?? "") === undefined) {
      throw new Refusal(at, "`$ref` names a schema or a `$defs` entry that does not exist");
    }
  }

  /**
   * The `type` of the schema `target` names, or `undefined` when it names none that exists; a
   * schema without `type` has the empty type.
   * @param {string} target
   * @returns {string | undefined}
   */
  targetType(target) {
    if (target.startsWith(FORM_REFERENCE)) {
      return this.known.forms.get(target.slice(FORM_REFERENCE.length));
    }
    if (target.startsWith(LOCAL_REFERENCE)) {
      const defs = asObject(this.root.$defs);
      const name = target.slice(LOCAL_REFERENCE.length);
      const entry = defs !== undefined && Object.hasOwn(defs, name) ? defs[name] : undefined;
      return entry === undefined ? undefined : (asText(asObject(entry)?.type) ?? "");
    }
    if (target === "#") {
      return this.common ? undefined : "object";
    }
    if (!target.endsWith(SCHEMA_SUFFIX)) {
      return undefined;
    }
    const contract = target.slice(0, -SCHEMA_SUFFIX.length);
    const exists = this.known.schemas.includes(contract);
    return !this.common && exists && this.own !== contract ? "object" : undefined;
  }

  /**
   * Checks the keyword `keyword` of value `inner`, at `at`, in a schema at `place` whose fields
   * are `fields`.
   * @param {string} keyword
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  keyword(keyword, inner, at, place, fields) {
    const object = asObject(inner);
    const list = asList(inner);
    if (keyword === "$defs" && object !== undefined) {
      this.eachSchema(inner, at, "form", []);
    } else if (keyword === "properties") {
      this.properties(inner, at, place, fields);
    } else if (keyword === "additionalProperties" && object !== undefined) {
      this.schema(inner, at, "inner", []);
    } else if (keyword === "items") {
      this.schema(inner, at, "inner", []);
    } else if (keyword === "oneOf" && list !== undefined) {
      this.oneOf(list, at);
    } else if (keyword === "allOf" && list !== undefined) {
      this.eachSchema(inner, at, "condition", fields);
    } else if (keyword === "if") {
      this.schema(inner, at, "when", fields);
    } else if (keyword === "then" || keyword === "else") {
      this.schema(inner, at, "branch", fields);
    } else if (keyword === "not") {
      this.schema(inner, at, "negation", fields);
    } else if (!this.accepts(keyword, inner, place, fields)) {
      throw new Refusal(at, "a form of the keyword the table of CON-1.26 does not accept");
    }
  }

  /**
   * Whether the keyword `keyword`, which holds no schema, has a form the table accepts.
   * @param {string} keyword
   * @param {Json} inner
   * @param {Place} place
   * @param {string[]} fields
   */
  accepts(keyword, inner, place, fields) {
    switch (keyword) {
      case "$schema":
      case "$id":
      case "title":
        return typeof inner === "string";
      case "const":
        return typeof inner === "string" || typeof inner === "boolean";
      case "type":
        return typeof inner === "string" && TYPES.has(inner);
      case "additionalProperties":
        return inner === false;
      case "propertyNames":
        return isIdentifierNames(inner);
      case "required":
        return namesOf(inner, fields, place === "negation");
      case "enum":
        return (
          (asList(inner)?.length ?? 0) > 0 &&
          (asList(inner) ?? []).every((value) => typeof value === "string")
        );
      case "minLength":
      case "maxLength":
      case "maxItems":
      case "minItems":
      case "minProperties":
      case "maxProperties":
        return isCount(inner);
      case "x-ceyx-code":
        return typeof inner === "string" && this.known.codes.includes(inner);
      case "minimum":
      case "maximum":
        return typeof inner === "number" && Number.isInteger(inner);
      case "pattern":
        return typeof inner === "string" && PATTERNS.has(inner);
      case "dependentRequired":
        return dependenciesValid(inner, fields);
      case VALUES_KEYWORD:
        return inner === VALUES_FORM;
      default:
        return false;
    }
  }

  /**
   * Checks `properties`: each a schema of the kind its place gives.
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  properties(inner, at, place, fields) {
    /** @type {Place} */
    let kind = "inner";
    if (place === "when") {
      kind = "whenProperty";
    } else if (place === "branch") {
      kind = "branchProperty";
    }
    const properties = asObject(inner);
    if (properties === undefined) {
      throw new Refusal(at, "`properties` is an object");
    }
    for (const [name, schema] of sortedEntries(properties)) {
      if (kind !== "inner" && !fields.includes(name)) {
        throw new Refusal(child(at, name), "a condition names a property of its object");
      }
      this.schema(schema, child(at, name), kind, fields);
    }
  }

  /**
   * Checks every schema of `inner`, an object for `$defs` or a list for `allOf`.
   * @param {Json} inner
   * @param {string} at
   * @param {Place} place
   * @param {string[]} fields
   */
  eachSchema(inner, at, place, fields) {
    const list = asList(inner);
    /** @type {[string, Json][]} */
    let schemas;
    if (list !== undefined && list.length > 0) {
      schemas = list.map((value, index) => [String(index), value]);
    } else if (asObject(inner) !== undefined) {
      schemas = sortedEntries(asObject(inner));
    } else {
      throw new Refusal(at, "a list or an object of schemas");
    }
    for (const [step, schema] of schemas) {
      this.schema(schema, child(at, step), place, fields);
    }
  }

  /**
   * Checks `oneOf`: schemas each of a different `type`.
   * @param {Json[]} alternatives
   * @param {string} at
   */
  oneOf(alternatives, at) {
    this.eachSchema(alternatives, at, "inner", []);
    /** @type {string[]} */
    const types = [];
    for (const alternative of alternatives) {
      const valueType = this.typeOf(asObject(alternative) ?? {});
      if (valueType === undefined || types.includes(valueType)) {
        throw new Refusal(at, "the schemas of `oneOf` are each of a different `type`");
      }
      types.push(valueType);
    }
  }

  /**
   * The `type` of `schema`, its own or that of the schema its `$ref` names.
   * @param {JsonObject} schema
   * @returns {string | undefined}
   */
  typeOf(schema) {
    const target = asText(schema.$ref);
    if (target === undefined) {
      return asText(schema.type);
    }
    const found = this.targetType(target);
    return found === "" ? undefined : found;
  }
}
